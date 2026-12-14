//! Intern's document-understanding engine.
//!
//! One local inference per document, over a distillation of the *whole*
//! document, producing a filename, a one-sentence description, and the verbatim
//! evidence behind every fact.
//!
//! By default nothing in this crate talks to anything but `127.0.0.1`, and
//! document text never leaves the machine. The one exception is deliberate and
//! off unless configured: [`hosted`], which sends the same distilled prompt to
//! a hosted model behind an API key the user supplied.
//!
//! ```no_run
//! use intern_engine::{Engine, ModelClient, DocumentSource, SourcePage, PageOrigin};
//!
//! let client = ModelClient::new("http://127.0.0.1:8080/v1/chat/completions", "key", "intern-local")?;
//! let engine = Engine::new(client);
//! let source = DocumentSource::from_pages(vec![SourcePage::new(1, "NOTICE OF TERMINATION", PageOrigin::Native)]);
//! let analysis = engine.analyze(&source, "pdf", &[])?;
//! println!("{} - {}", analysis.filename, analysis.description);
//! # Ok::<(), intern_engine::EngineError>(())
//! ```

#![deny(unsafe_code)]

pub mod client;
pub mod compose;
pub mod cues;
pub mod distill;
pub mod domain;
pub mod download;
pub mod engine;
pub mod error;
pub mod evidence;
pub mod facts;
pub mod fingerprint;
pub mod hosted;
pub mod house_style;
pub mod index;
pub mod infer;
pub mod legacy;
pub mod logs;
pub mod manifest;
pub mod naming;
pub mod own_names;
pub mod party_direction;
pub(crate) mod phrases;
mod process;
pub mod profile;
pub mod prompt;
pub mod retrieve;
pub mod review_level;
pub mod server;
pub mod setup;
pub mod slots;
pub mod structure;
#[cfg(test)]
mod test_support;
pub mod text;
pub mod tiers;
pub mod validate;
pub mod worker;

pub use client::{EvidenceHandles, ModelClient, ModelRequest, NoModel, Proposer, ProposerReply};
pub use distill::{DigestBudget, DocumentDigest, distill, source_from_text};
pub use domain::*;
pub use engine::{Engine, Pipeline, PreparedDigest, PreparedEvidence, estimated_prompt_tokens};
pub use error::{EngineError, EngineErrorCode, EngineResult};
pub use hosted::{HostedClient, HostedModelConfig, HostedProvider};
pub use house_style::{
    HouseRule, HouseStyle, RuleKind, approved_party, compose_styled_filename, is_a_spelling,
    lesson_from_edit, named_parties, party_and_more, proposed_party, respelled_party, same_stem,
};
pub use manifest::{ModelFile, ModelManifest, ModelRole, ModelTier, TierModel};
pub use naming::{
    compose_filename, date_in_filename, is_junk_filename, party_as_named, sanitize_folder_name,
};
pub use own_names::{
    EditedName, Entity, EntityKind, NameView, counterparty_view, is_organization, is_own_name,
    without_legal_form,
};
pub use profile::PromptProfile;
pub use review_level::{Readiness, ReviewLevel, readiness};
pub use server::{LlamaServer, ServerOptions};
pub use structure::{StructuredDocument, StructuredPage, structured};
pub use tiers::{EscalationReason, ModelPreference, TierPlan};
pub use validate::validate;
pub use worker::{
    DocumentExtractor, ExtractFailure, ExtractProgress, ExtractionTimings, SupervisedWorker,
    prepare_worker_temp_root,
};

/// Semantic version of the engine's input/output contract.
///
/// Callers that persist [`DocumentAnalysis`] should record this alongside it.
///
/// 2 added, without removing anything, the evidence pipeline's facts
/// ([`ModelProposal::facts`], [`DocumentAnalysis::facts`]) and the index and
/// retrieval figures in [`AnalysisTelemetry`]. Every addition reads as absent
/// from an analysis stored under 1, and none refuses a field it does not
/// know, so a version-1 reader still reads a version-2 analysis.
///
/// 3 added, the same way, which local model read a document
/// ([`AnalysisTelemetry::read_by`]).
///
/// 4 added, the same way, the identity of the request a reply answered, of
/// the model file that gave it and of the runtime that ran it
/// ([`AnalysisTelemetry::request_sha256`], [`AnalysisTelemetry::model_sha256`],
/// [`AnalysisTelemetry::runtime_sha256`]).
pub const ENGINE_CONTRACT_VERSION: u32 = 4;

#[cfg(feature = "benchmark-transport")]
pub mod benchmark_transport;
