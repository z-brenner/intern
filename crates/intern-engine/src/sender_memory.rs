//! Sender memory: what a person has already confirmed about documents laid
//! out like this one.
//!
//! People file the same senders again and again: a council's minutes every
//! month, a station's invoices every flight, a regulator's letters to one
//! firm after another. ATLAS reads each of them as if it had never seen the
//! sender, so the doubts that hold a reading for review - which side a
//! party is on, whether the type is the document's own, how sure the model
//! was of the names - come back on every one, though a person settled them
//! on the first.
//!
//! This memory keeps, for every name a person confirmed in review, the
//! words at the top of the document's first page (its letterhead, title
//! block or form heading: its [`Layout`]) beside what the person confirmed:
//! the joining word, the parties, the type and the role of the date. A
//! later document whose layout is close enough to remembered ones is
//! *recalled* against them, and where its own reading agrees with what a
//! person confirmed, the doubts that agreement answers are settled
//! ([`SenderMemory::settle`]):
//!
//! * the parties, when the reading names exactly the parties a recalled
//!   confirmation named, with the same joining word:
//!   [`ReviewReason::PartyUnsupported`], [`ReviewReason::PartyMissing`], and - when the least probable token of
//!   the date alone clears the same threshold the whole gate uses, and the
//!   model's own confidence is at least [`READY_CONFIDENCE`] -
//!   [`ReviewReason::LowConfidence`]: the names are what a person already
//!   said they are, so only the date is left for the model's doubt to speak
//!   to;
//! * the joining word alone, when the parties are settled, or when at least
//!   two confirmations were recalled ([`MIN_RECALLED_FOR_SIDE`]), every one
//!   used one joining word, and the reading uses it too - a regulator's
//!   letters to one firm after another: [`ReviewReason::PartyRoleUnconfirmed`];
//! * the type, when the reading's type is one a recalled confirmation gave:
//!   [`ReviewReason::TypeMissing`], [`ReviewReason::TypeUnsupported`] and
//!   [`ReviewReason::TypeInferred`].
//!
//! Nothing is settled at all for a layout on which the model's date was ever
//! not the one the person confirmed: the date is the one fact memory cannot
//! check, so a sender whose paper the model has misdated keeps every hold.
//!
//! It never changes a reading's date, type or parties, and it never settles
//! a date reason, a parser warning, the model's own request for review, the
//! quick model's readings or any reason it does not name: a reading with
//! any of those still waits. It learns only from names a person confirmed,
//! never from a name ATLAS filed on its own, so a wrong name filed without
//! review teaches it nothing.
//!
//! Laboratory status (December 2026): off by default, measured by
//! `intern-bench run --replay ... --sender-memory`, which simulates a person
//! confirming the gold name of every document left in review, in the
//! order the gold lists them. Not wired into the queue.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::domain::{
    DocumentAnalysis, DocumentSource, PartyRelation, ProposalStatus, ReviewReason,
};
use crate::validate::READY_CONFIDENCE;

/// How many characters of the first page with text make its layout: about
/// the letterhead and the heading of a letter, or the title block of a form
/// or an invoice. Longer heads take in the subject line and the addressee,
/// which change from one letter of a series to the next: on the development
/// series 300 characters recalled 91 of 193 same-sender pairs where 600
/// recalled 64 (`bench/reports/sender-memory-2026-12`).
pub const LAYOUT_CHARACTERS: usize = 300;
/// A layout with fewer distinct words than this says too little to tell one
/// sender's paper from another's, and is never remembered or recalled.
pub const MIN_LAYOUT_WORDS: usize = 6;
/// Two layouts this similar or more (the share of their words they have in
/// common, Jaccard) are taken for the same sender's paper.
pub const RECALL_SIMILARITY: f64 = 0.5;
/// How many recalled confirmations, all with one joining word, settle the
/// joining word of a reading that names parties no confirmation named - a
/// regulator's letters to one firm after another. One confirmation says
/// what one document was; two that agree say how the sender's paper is
/// named.
pub const MIN_RECALLED_FOR_SIDE: usize = 2;
/// How many confirmations are kept; the oldest go first.
pub const CAPACITY: usize = 2_000;

/// Words a layout leaves out: month names, which change from one document
/// of a series to the next, and words every letter carries.
const IGNORED: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "jan",
    "feb",
    "mar",
    "apr",
    "jun",
    "jul",
    "aug",
    "sep",
    "sept",
    "oct",
    "nov",
    "dec",
    "the",
    "and",
    "for",
    "with",
    "from",
    "this",
    "that",
    "are",
    "was",
    "were",
    "has",
    "have",
    "not",
    "you",
    "your",
    "our",
    "its",
    "their",
    "dear",
    "sir",
    "madam",
    "subject",
    "date",
    "page",
];

/// The words at the top of a document's first page with text: lowercase
/// runs of three or more letters, digits and punctuation dropped, month
/// names and the commonest words left out ([`IGNORED`]).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Layout {
    words: BTreeSet<String>,
}

impl Layout {
    /// The layout of `source`, or `None` when its top says too little
    /// ([`MIN_LAYOUT_WORDS`]).
    pub fn of(source: &DocumentSource) -> Option<Self> {
        let text = source
            .pages
            .iter()
            .map(|page| page.text.as_str())
            .find(|text| !text.trim().is_empty())?;
        Self::of_text(text)
    }

    /// The layout of a page's text.
    pub fn of_text(text: &str) -> Option<Self> {
        let head: String = text.chars().take(LAYOUT_CHARACTERS).collect();
        let mut words = BTreeSet::new();
        let mut word = String::new();
        let mut flush = |word: &mut String| {
            if word.chars().count() >= 3 && !IGNORED.contains(&word.as_str()) {
                words.insert(std::mem::take(word));
            } else {
                word.clear();
            }
        };
        for character in head.chars() {
            if character.is_alphabetic() {
                word.extend(character.to_lowercase());
            } else {
                flush(&mut word);
            }
        }
        flush(&mut word);
        (words.len() >= MIN_LAYOUT_WORDS).then_some(Self { words })
    }

    /// The share of the two layouts' words they have in common.
    pub fn similarity(&self, other: &Self) -> f64 {
        let shared = self.words.intersection(&other.words).count();
        let all = self.words.len() + other.words.len() - shared;
        if all == 0 {
            0.0
        } else {
            shared as f64 / all as f64
        }
    }
}

/// What a person confirmed about one document, as sender memory keeps it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Confirmation {
    pub layout: Layout,
    pub relation: PartyRelation,
    /// The confirmed parties' keys ([`key`]), sorted.
    pub parties: Vec<String>,
    /// The confirmed type's key, empty for none.
    pub document_type: String,
    /// Whether the date the person confirmed was the model's own.
    pub date_kept: bool,
}

/// What a person confirmed, before it is remembered.
#[derive(Clone, Debug, Default)]
pub struct Confirmed<'a> {
    pub relation: PartyRelation,
    pub parties: &'a [String],
    pub document_type: Option<&'a str>,
    /// Whether the person kept the date the model read.
    pub date_kept: bool,
}

/// Which doubts sender memory settled on a reading, and against how many
/// remembered confirmations.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Settled {
    /// Confirmations whose layout was close enough to recall.
    pub recalled: usize,
    /// Whether on one of them the model's date was not the one confirmed,
    /// which settles nothing.
    pub misdated: bool,
    pub direction: bool,
    pub parties: bool,
    pub document_type: bool,
    /// The reasons taken off the reading, in its order.
    pub lifted: Vec<ReviewReason>,
}

/// The confirmations a person has made, newest last.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct SenderMemory {
    confirmations: Vec<Confirmation>,
}

/// The form a name or a type is compared under: case, punctuation and
/// spacing disregarded, words never loosened.
pub fn key(value: &str) -> String {
    crate::house_style::HouseRule::key(value)
}

impl SenderMemory {
    pub fn len(&self) -> usize {
        self.confirmations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.confirmations.is_empty()
    }

    /// Remembers what a person confirmed about `source`. A document whose
    /// top says too little is not remembered.
    pub fn learn(&mut self, source: &DocumentSource, confirmed: &Confirmed<'_>) {
        let Some(layout) = Layout::of(source) else {
            return;
        };
        let mut parties: Vec<String> = confirmed
            .parties
            .iter()
            .map(|party| key(party))
            .filter(|party| !party.is_empty())
            .collect();
        parties.sort();
        parties.dedup();
        self.confirmations.push(Confirmation {
            layout,
            relation: confirmed.relation,
            parties,
            document_type: confirmed.document_type.map(key).unwrap_or_default(),
            date_kept: confirmed.date_kept,
        });
        if self.confirmations.len() > CAPACITY {
            let excess = self.confirmations.len() - CAPACITY;
            self.confirmations.drain(..excess);
        }
    }

    /// The confirmations whose layout is close enough to `layout`'s.
    fn recall(&self, layout: &Layout) -> Vec<&Confirmation> {
        self.confirmations
            .iter()
            .filter(|confirmation| confirmation.layout.similarity(layout) >= RECALL_SIMILARITY)
            .collect()
    }

    /// Takes off `analysis` the doubts that what a person confirmed about
    /// documents laid out like `source` answers, and says which. A reading
    /// with no reason left is ready; one with reasons left is judged by
    /// [`crate::review_level::readiness`] as before. `date_token_min` is
    /// the least probability among the date's own tokens
    /// ([`crate::client::date_token_min`]); `token_threshold` is the gate's
    /// threshold, `None` when no token gate is in force.
    pub fn settle(
        &self,
        analysis: &mut DocumentAnalysis,
        source: &DocumentSource,
        date_token_min: Option<f32>,
        token_threshold: Option<f32>,
    ) -> Settled {
        let mut settled = Settled::default();
        if analysis.status == ProposalStatus::Ready || analysis.review_reasons.is_empty() {
            return settled;
        }
        let Some(layout) = Layout::of(source) else {
            return settled;
        };
        let recalled = self.recall(&layout);
        settled.recalled = recalled.len();
        settled.misdated = recalled.iter().any(|confirmation| !confirmation.date_kept);
        if recalled.is_empty() || settled.misdated {
            return settled;
        }
        let proposal = &analysis.proposal;
        let relation = proposal.party_relation;
        let mut parties: Vec<String> = proposal.parties.iter().map(|party| key(party)).collect();
        parties.sort();
        parties.dedup();
        settled.parties = relation != PartyRelation::None
            && !parties.is_empty()
            && recalled.iter().any(|confirmation| {
                confirmation.relation == relation && confirmation.parties == parties
            });
        let one_word = recalled.len() >= MIN_RECALLED_FOR_SIDE
            && recalled
                .iter()
                .all(|confirmation| confirmation.relation == relation);
        settled.direction = settled.parties || (relation != PartyRelation::None && one_word);
        let document_type = proposal
            .document_type
            .as_deref()
            .map(key)
            .unwrap_or_default();
        settled.document_type = !document_type.is_empty()
            && document_type != "document"
            && recalled
                .iter()
                .any(|confirmation| confirmation.document_type == document_type);
        let model_sure = analysis
            .model_proposal
            .as_ref()
            .is_some_and(|model| model.confidence >= READY_CONFIDENCE);
        let date_sure = match (date_token_min, token_threshold) {
            (Some(least), Some(threshold)) => least >= threshold,
            (_, None) => true,
            (None, Some(_)) => false,
        };
        let lifts = |reason: ReviewReason| match reason {
            ReviewReason::PartyRoleUnconfirmed => settled.direction,
            ReviewReason::PartyUnsupported | ReviewReason::PartyMissing => settled.parties,
            ReviewReason::LowConfidence => settled.parties && model_sure && date_sure,
            ReviewReason::TypeMissing
            | ReviewReason::TypeUnsupported
            | ReviewReason::TypeInferred => settled.document_type,
            _ => false,
        };
        let (lifted, kept): (Vec<_>, Vec<_>) = analysis
            .review_reasons
            .iter()
            .copied()
            .partition(|reason| lifts(*reason));
        settled.lifted = lifted;
        analysis.review_reasons = kept;
        if analysis.review_reasons.is_empty() {
            analysis.status = ProposalStatus::Ready;
        }
        settled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        AnalysisTelemetry, Evidence, ModelProposal, PageOrigin, SourcePage, ValidatedProposal,
    };

    const HEAD: &str = "Northfield Parish Council\nThe Old School House, Mill Lane, Northfield NF1 2AB\nClerk to the Council: clerk@northfield.example\nMinutes of the meeting of the Parish Council held on 3 March 2026";

    fn source(text: &str) -> DocumentSource {
        DocumentSource {
            pages: vec![SourcePage::new(1, text, PageOrigin::Native)],
            ..DocumentSource::default()
        }
    }

    fn analysis(reasons: Vec<ReviewReason>, parties: &[&str], kind: &str) -> DocumentAnalysis {
        DocumentAnalysis {
            filename: String::new(),
            description: String::new(),
            status: ProposalStatus::NeedsReview,
            review_reasons: reasons,
            proposal: ValidatedProposal {
                document_type: Some(kind.to_owned()),
                document_date: Some("2026-04-07".to_owned()),
                date_role: None,
                parties: parties.iter().map(|party| (*party).to_owned()).collect(),
                party_relation: PartyRelation::For,
                description: String::new(),
                confidence: 1.0,
                evidence: Evidence::default(),
            },
            telemetry: AnalysisTelemetry::default(),
            model_proposal: Some(ModelProposal {
                confidence: 1.0,
                ..ModelProposal::default()
            }),
            stated_dates: Vec::new(),
            text_fingerprint: None,
            token_confidence: None,
            facts: None,
        }
    }

    fn remembered() -> SenderMemory {
        let mut memory = SenderMemory::default();
        memory.learn(
            &source(HEAD),
            &Confirmed {
                relation: PartyRelation::For,
                parties: &["Northfield Parish Council".to_owned()],
                document_type: Some("Meeting Minutes"),
                date_kept: true,
            },
        );
        memory
    }

    fn next_month() -> DocumentSource {
        source(&HEAD.replace("3 March", "7 April"))
    }

    #[test]
    fn a_layout_ignores_months_digits_and_short_words() {
        let march = Layout::of_text(HEAD).unwrap();
        let april = Layout::of_text(&HEAD.replace("3 March", "7 April")).unwrap();
        assert!((march.similarity(&april) - 1.0).abs() < f64::EPSILON);
        assert!(Layout::of_text("Dear Sir, 12 May 2026").is_none());
    }

    #[test]
    fn a_reading_that_agrees_with_what_a_person_confirmed_is_released() {
        let memory = remembered();
        let mut reading = analysis(
            vec![
                ReviewReason::PartyRoleUnconfirmed,
                ReviewReason::TypeMissing,
                ReviewReason::LowConfidence,
            ],
            &["Northfield Parish Council"],
            "Meeting Minutes",
        );
        let settled = memory.settle(&mut reading, &next_month(), Some(0.9), Some(0.7));
        assert!(settled.direction && settled.parties && settled.document_type);
        assert!(reading.review_reasons.is_empty());
        assert_eq!(reading.status, ProposalStatus::Ready);
    }

    #[test]
    fn an_unsure_date_still_holds_the_reading() {
        let memory = remembered();
        let mut reading = analysis(
            vec![ReviewReason::LowConfidence],
            &["Northfield Parish Council"],
            "Meeting Minutes",
        );
        memory.settle(&mut reading, &next_month(), Some(0.4), Some(0.7));
        assert_eq!(reading.review_reasons, vec![ReviewReason::LowConfidence]);
        let mut untraced = analysis(
            vec![ReviewReason::LowConfidence],
            &["Northfield Parish Council"],
            "Meeting Minutes",
        );
        memory.settle(&mut untraced, &next_month(), None, Some(0.7));
        assert_eq!(untraced.review_reasons, vec![ReviewReason::LowConfidence]);
    }

    #[test]
    fn another_party_or_reason_is_not_settled() {
        let memory = remembered();
        let mut other = analysis(
            vec![
                ReviewReason::PartyUnsupported,
                ReviewReason::DateUnsupported,
            ],
            &["Mill Lane Residents"],
            "Meeting Minutes",
        );
        let settled = memory.settle(&mut other, &next_month(), Some(0.9), Some(0.7));
        assert!(!settled.direction && !settled.parties);
        assert_eq!(
            other.review_reasons,
            vec![
                ReviewReason::PartyUnsupported,
                ReviewReason::DateUnsupported
            ]
        );
    }

    #[test]
    fn two_confirmations_with_one_joining_word_settle_the_side_alone() {
        let mut memory = remembered();
        memory.learn(
            &source(&HEAD.replace("3 March", "5 May")),
            &Confirmed {
                relation: PartyRelation::For,
                parties: &["Northfield Parish Council Planning Committee".to_owned()],
                document_type: Some("Meeting Minutes"),
                date_kept: true,
            },
        );
        let mut reading = analysis(
            vec![
                ReviewReason::PartyRoleUnconfirmed,
                ReviewReason::PartyUnsupported,
            ],
            &["Mill Lane Allotment Society"],
            "Meeting Minutes",
        );
        let settled = memory.settle(&mut reading, &next_month(), Some(0.9), Some(0.7));
        assert!(settled.direction && !settled.parties);
        assert_eq!(reading.review_reasons, vec![ReviewReason::PartyUnsupported]);
    }

    #[test]
    fn a_sender_the_model_once_misdated_keeps_every_hold() {
        let mut memory = remembered();
        memory.learn(
            &source(&HEAD.replace("3 March", "5 May")),
            &Confirmed {
                relation: PartyRelation::For,
                parties: &["Northfield Parish Council".to_owned()],
                document_type: Some("Meeting Minutes"),
                date_kept: false,
            },
        );
        let mut reading = analysis(
            vec![ReviewReason::PartyRoleUnconfirmed],
            &["Northfield Parish Council"],
            "Meeting Minutes",
        );
        let settled = memory.settle(&mut reading, &next_month(), Some(0.9), Some(0.7));
        assert!(settled.misdated && settled.lifted.is_empty());
        assert_eq!(
            reading.review_reasons,
            vec![ReviewReason::PartyRoleUnconfirmed]
        );
    }

    #[test]
    fn another_senders_paper_recalls_nothing() {
        let memory = remembered();
        let mut reading = analysis(
            vec![ReviewReason::TypeMissing],
            &["Northfield Parish Council"],
            "Meeting Minutes",
        );
        let elsewhere = source(
            "Harbour Board of Westhaven\nQuay Street, Westhaven WH3 9QT\nNotice of a public hearing on harbour dues and berthing charges",
        );
        assert_eq!(
            memory.settle(&mut reading, &elsewhere, None, None).recalled,
            0
        );
        assert_eq!(reading.review_reasons, vec![ReviewReason::TypeMissing]);
    }
}
