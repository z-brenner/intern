//! Scoring the corpus again from a recording: no worker, no model.
//!
//! Each document's recorded text goes through [`Engine::analyze`] - the
//! real entry point, token-fitting included - with the model replaced by a
//! [`LookupProposer`] that answers each prompt with the reply recorded for
//! it. Everything after the model (validation, evidence checks, inference
//! of roles and types, naming) runs as the code now is, so a change to any
//! of it is scored as a live run would score it.
//!
//! The engine is configured as the app configures it now - today's digest
//! budget and the local server's context - not as the recording says it
//! was. A change to either in code changes the prompts of the documents it
//! touches, and replay must see that: had it rebuilt the recorded prompts
//! from the recorded configuration, every hash would still match and the
//! old replies would be scored as if the change had not happened. When the
//! recording's configuration differs from today's, the run also says so
//! loudly ([`configuration_change`]).
//!
//! A prompt the recording has no reply for means the engine now asks
//! something the model was never asked: the document is `stale_prompt`,
//! and the run fails unless staleness is allowed (`--allow-stale` scores it
//! from the reply the recorded run ended on, marked `stale`). A document
//! whose bytes differ from the ones recorded is `stale_fixture`; one the
//! recording lacks is `unrecorded`; either always fails the run and needs
//! recording again, whatever `--allow-stale` says. Timings and memory are
//! the recording's, flagged.

use std::{collections::BTreeMap, path::Path};

use intern_engine::sender_memory::{Confirmed, SenderMemory};
use intern_engine::{DigestBudget, DocumentSource, Engine, PartyRelation};
use serde_json::Value;

use crate::{
    gold::GoldDocument,
    pipeline::EngineSettings,
    record::{
        COMPLETED, DocumentRecord, EXTRACTION_FAILED, MODEL_FAILED, Observation, PENDING,
        STALE_FIXTURE, STALE_PROMPT, UNRECORDED, scored_record,
    },
    recording::{ExchangeLog, LookupProposer, RecordedExtraction, Recording, sha256_hex},
    timing,
};

/// The generator's manifest: each generated file's SHA-256.
#[derive(Clone, Debug, Default)]
pub struct Manifest {
    pub files: BTreeMap<String, String>,
}

impl Manifest {
    /// Reads `{"files": [{"file", "sha256", ...}]}`, the shape the fixture
    /// generator writes, and tolerates the same facts nested or keyed by
    /// file name: anything carrying a `sha256` beside a `file`, `name`, or
    /// `path`, or an object of such entries keyed by file.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let value: Value = serde_json::from_slice(bytes)
            .map_err(|error| format!("cannot parse manifest: {error}"))?;
        let mut manifest = Self::default();
        collect(&value, None, &mut manifest.files);
        if manifest.files.is_empty() {
            return Err("manifest lists no file with a sha256".to_owned());
        }
        Ok(manifest)
    }

    pub fn sha256(&self, file: &str) -> Option<&str> {
        self.files.get(file).map(String::as_str)
    }
}

fn collect(value: &Value, key: Option<&str>, files: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(object) => {
            if let Some(sha) = object.get("sha256").and_then(Value::as_str) {
                let name = ["file", "name", "path"]
                    .iter()
                    .find_map(|field| object.get(*field).and_then(Value::as_str))
                    .or(key);
                if let Some(name) = name {
                    files.insert(name.to_owned(), sha.to_owned());
                }
            }
            for (child_key, child) in object {
                if child.is_object() || child.is_array() {
                    collect(child, Some(child_key), files);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect(item, None, files);
            }
        }
        _ => {}
    }
}

/// The digest budget the app uses now, which replay rebuilds prompts with.
pub fn current_budget() -> DigestBudget {
    DigestBudget::default()
}

/// The context the local server runs with now, which the engine fits
/// prompts to.
pub fn current_context() -> Option<usize> {
    Some(intern_engine::server::CONTEXT_TOKENS as usize)
}

/// How the configuration the recording was made with differs from the one
/// the engine uses now, or `None` when they agree. Replay uses today's, so
/// every document whose prompt the difference changes is `stale_prompt`.
pub fn configuration_change(recording: &Recording) -> Option<String> {
    crate::pipeline::configuration_change(recording, &EngineSettings::default())
        .unwrap_or_else(Some)
}

pub fn replay_document(
    document: &GoldDocument,
    recording: &Recording,
    manifest: Option<&Manifest>,
    corpus: &Path,
    allow_stale: bool,
    settings: &EngineSettings,
) -> DocumentRecord {
    replay_document_with(
        document,
        recording,
        manifest,
        corpus,
        allow_stale,
        settings,
        None,
    )
}

/// [`replay_document`] with sender memory: the reading is settled against
/// `memory` before it is scored, and a document left in review is then
/// confirmed into it under its gold name, as the person reviewing it would
/// name it ([`learn_from_gold`]).
pub fn replay_document_with(
    document: &GoldDocument,
    recording: &Recording,
    manifest: Option<&Manifest>,
    corpus: &Path,
    allow_stale: bool,
    settings: &EngineSettings,
    memory: Option<&mut SenderMemory>,
) -> DocumentRecord {
    let unscored = |status: &str, error: Option<String>| {
        let mut record = DocumentRecord::for_document(document, status);
        record.replayed = true;
        record.error = error;
        record
    };
    // Added or regenerated before anyone could record it: neither scored
    // nor counted against the run.
    if document.is_pending() {
        return unscored(PENDING, None);
    }
    let Some(recorded) = recording.document(&document.id) else {
        return unscored(UNRECORDED, None);
    };
    // The document must be the one the recording was made from. The
    // manifest says what the generator makes now, without the corpus
    // having to be generated; failing that, the file itself.
    let current = manifest
        .and_then(|manifest| manifest.sha256(&document.file).map(str::to_owned))
        .or_else(|| {
            std::fs::read(corpus.join(&document.file))
                .ok()
                .map(|bytes| sha256_hex(&bytes))
        });
    // A manifest was given to vouch for every document, and this one is not
    // in it, nor is there a file to hash - CI, where the corpus is not
    // generated. It is not known to be the document recorded, so it is not
    // scored as if it were. With no manifest at all, nothing was asked to be
    // verified; `run` says so once for the whole replay.
    if current.is_none() && manifest.is_some() {
        return unscored(
            STALE_FIXTURE,
            Some("not in the manifest, and no file to check the recording against".to_owned()),
        );
    }
    if let Some(current) = &current {
        match &recorded.sha256 {
            Some(was) if was == current => {}
            Some(was) => {
                return unscored(
                    STALE_FIXTURE,
                    Some(format!(
                        "recorded from {}, now {}",
                        short(was),
                        short(current)
                    )),
                );
            }
            // A hand-edited or partial recording: nothing says which bytes
            // the stored extraction came from.
            None => {
                return unscored(
                    STALE_FIXTURE,
                    Some("the recording does not say which bytes it was made from".to_owned()),
                );
            }
        }
    }
    // The worker picks its reader by extension, so the same bytes under
    // another name are not the document recorded.
    if recorded.file != document.file {
        return unscored(
            STALE_FIXTURE,
            Some(format!(
                "recorded as {}, now {}",
                recorded.file, document.file
            )),
        );
    }

    let source = match &recorded.extraction {
        RecordedExtraction::Failed { code } => {
            return scored_record(
                document,
                Observation {
                    status: EXTRACTION_FAILED,
                    error: Some(code.clone()),
                    analysis: None,
                    source: None,
                    budget: current_budget(),
                    retrieval: &settings.retrieval,
                    review_level: settings.review_level,
                    exchanges: &[],
                    last_prompt: None,
                    timings: recorded_timings(&recorded.timings),
                    timings_recorded: true,
                    memory: recorded.memory,
                    replayed: true,
                    stale: false,
                },
            );
        }
        RecordedExtraction::Parsed { source } => source,
    };

    let log = ExchangeLog::default();
    let lookup = LookupProposer::new(
        &recorded.exchanges,
        settings.context(),
        allow_stale,
        log.clone(),
    );
    let misses = lookup.misses();
    let engine =
        settings.configure(Engine::with_proposer(Box::new(lookup)).with_budget(current_budget()));
    let result = engine.analyze(source, document.extension(), &[]);
    let (exchanges, last_prompt) = log.take();
    let missed = misses
        .lock()
        .map(|misses| misses.clone())
        .unwrap_or_default();
    let stale = !missed.is_empty();
    if stale && !allow_stale {
        let mut record = unscored(
            STALE_PROMPT,
            Some(format!(
                "prompt {} was never recorded; the recording answered {}",
                short(&missed[0]),
                recorded
                    .exchanges
                    .iter()
                    .map(|exchange| short(&exchange.prompt_sha256))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        );
        record.prompt_sha256 = exchanges
            .iter()
            .map(|exchange| exchange.prompt_sha256.clone())
            .collect();
        return record;
    }
    let mut result = result;
    let mut settled = None;
    if let (Some(memory), Ok(analysis)) = (memory.as_deref(), result.as_mut()) {
        let date_min = last_trace(&recorded.exchanges, &exchanges)
            .and_then(intern_engine::client::date_token_min);
        settled = Some(memory.settle(analysis, source, date_min, settings.min_token_confidence));
    }
    let (status, error, analysis) = match &result {
        Ok(analysis) => (COMPLETED, None, Some(analysis)),
        Err(error) => (MODEL_FAILED, Some(error.code().as_str().to_owned()), None),
    };
    let mut record = scored_record(
        document,
        Observation {
            status,
            error,
            analysis,
            source: Some(source),
            budget: current_budget(),
            retrieval: &settings.retrieval,
            review_level: settings.review_level,
            exchanges: &exchanges,
            last_prompt: last_prompt.as_deref(),
            timings: recorded_timings(&recorded.timings),
            timings_recorded: true,
            memory: recorded.memory,
            replayed: true,
            stale,
        },
    );
    if let Some(memory) = memory {
        record.sender_memory = settled;
        if let Some(analysis) = analysis
            && record.readiness.as_deref() != Some("ready")
        {
            learn_from_gold(memory, source, document, analysis, &record);
        }
    }
    record
}

/// The token trace of the reply the engine ended on: the recorded reply to
/// the last prompt it sent.
fn last_trace<'a>(
    recorded: &'a [crate::recording::Exchange],
    sent: &[crate::recording::Exchange],
) -> Option<&'a [intern_engine::TokenTraceEntry]> {
    let last = sent.last()?;
    recorded
        .iter()
        .rev()
        .find(|exchange| exchange.prompt_sha256 == last.prompt_sha256)
        .and_then(|exchange| exchange.reply.token_trace())
}

/// Confirms `document` into `memory` as a person reviewing `analysis`
/// would name it: they keep each part of the reading the gold accepts - the
/// parties with their joining word, the type, the date, as the record's own
/// scores judge them - and write the gold's own for each part it does not.
/// A gold with no parties or no joining word it can read confirms what it
/// has.
pub fn learn_from_gold(
    memory: &mut SenderMemory,
    source: &DocumentSource,
    document: &GoldDocument,
    analysis: &intern_engine::DocumentAnalysis,
    record: &DocumentRecord,
) {
    let gold = &document.gold;
    let right = |score: &str| {
        record
            .scores
            .get(score)
            .and_then(serde_json::Value::as_bool)
            == Some(true)
    };
    let proposal = &analysis.proposal;
    let (relation, parties) = if right("parties_correct") && right("relation_correct") {
        (proposal.party_relation, proposal.parties.clone())
    } else {
        let relation = gold
            .party_relation
            .as_deref()
            .and_then(|word| {
                PartyRelation::ALL
                    .into_iter()
                    .find(|relation| relation.as_str() == word)
            })
            .unwrap_or_default();
        (relation, gold.parties.clone().unwrap_or_default())
    };
    let document_type = if right("type_correct") {
        proposal.document_type.as_deref()
    } else {
        gold.document_type.as_deref()
    };
    let date_kept = proposal.document_date.as_deref().is_some_and(|date| {
        gold.document_date.as_deref() == Some(date)
            || gold
                .acceptable_dates
                .iter()
                .any(|accepted| accepted == date)
    });
    memory.learn(
        source,
        &Confirmed {
            relation,
            parties: &parties,
            document_type,
            date_kept,
        },
    );
}

/// The recording's timings, with every metric this build knows present.
fn recorded_timings(recorded: &timing::Timings) -> timing::Timings {
    let mut timings = timing::empty();
    timings.extend(
        recorded
            .iter()
            .map(|(key, value)| (key.clone(), value.clone())),
    );
    timings
}

fn short(sha: &str) -> String {
    sha.chars().take(12).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configuration_change_since_the_recording_is_named() {
        let mut recording = Recording {
            schema_version: crate::recording::RECORDING_SCHEMA_VERSION,
            suite: String::new(),
            recorded_at: String::new(),
            model: Default::default(),
            context_tokens: current_context(),
            budget_characters: current_budget().max_characters,
            engine: EngineSettings::default().header(),
            machine: Default::default(),
            git_commit: None,
            worker: None,
            note: String::new(),
            documents: Vec::new(),
        };
        assert_eq!(configuration_change(&recording), None);
        recording.budget_characters = 9_000;
        recording.context_tokens = Some(16_384);
        let change = configuration_change(&recording).unwrap();
        let budget = current_budget().max_characters;
        let context = current_context().unwrap();
        assert!(
            change.contains(&format!(
                "a digest budget of 9000 characters (now {budget})"
            )),
            "{change}"
        );
        assert!(
            change.contains(&format!("16384 context tokens (now {context})")),
            "{change}"
        );
        assert!(change.ends_with("record again"), "{change}");
    }

    #[test]
    fn the_manifest_is_read_in_the_generators_shape_and_tolerated_in_others() {
        let generator = br#"{"schema_version": 1, "generator": {"node": "24"}, "files": [{"file": "a.pdf", "size": 3, "sha256": "aaa"}, {"file": "b.docx", "sha256": "bbb"}]}"#;
        let manifest = Manifest::parse(generator).unwrap();
        assert_eq!(manifest.sha256("a.pdf"), Some("aaa"));
        assert_eq!(manifest.sha256("b.docx"), Some("bbb"));

        let keyed = br#"{"files": {"c.png": {"sha256": "ccc", "size": 1}}}"#;
        assert_eq!(Manifest::parse(keyed).unwrap().sha256("c.png"), Some("ccc"));
        let nested =
            br#"{"documents": [{"id": "d", "files": [{"name": "d.eml", "sha256": "ddd"}]}]}"#;
        assert_eq!(
            Manifest::parse(nested).unwrap().sha256("d.eml"),
            Some("ddd")
        );
        assert!(Manifest::parse(br#"{"files": []}"#).is_err());
    }
}
