//! Deterministic composition: how a document's parties read in its filename,
//! and its one-sentence description, built from validated facts.
//!
//! The evidence pipeline asks the model for facts only - what the document
//! is, its date, its parties and their roles, and its subject; a reply in
//! named fields may add its number and a key fact or two - and everything
//! stylistic is decided here, by rules a test can pin:
//!
//! * [`DocumentClass::of`] sorts a validated type into a class.
//! * [`relation_from_roles`] picks the filename's parties and the word that
//!   joins them from the class and the roles validation found support for.
//!   A role nothing in the document supports decides it only where the
//!   supported ones settle nothing, and the relation then says so, for the
//!   name to wait for a person.
//! * [`describe`] fills a template for the class, dropping optional parts
//!   in a fixed order until the sentence fits.
//!
//! Everything here is pure. House style and the firm's own names apply
//! afterwards, to the filename and the folder only, exactly as they do for
//! the digest pipeline; the description keeps the document's own spellings.

use crate::domain::{DocumentClass, PartyRelation, PartyRole};
use crate::validate::MAX_DESCRIPTION_WORDS;

/// The fewest words a description may have before the date is added to it.
const MIN_DESCRIPTION_WORDS: usize = 6;
/// A subject shortened to fit keeps at most this many words.
const SHORT_SUBJECT_WORDS: usize = 6;

/// The kinds of release an organization publishes - a regulator's notice
/// of an enforcement action, a press office's announcement - as a type
/// names them. Each is a record of what it announces, about its subject;
/// only a release a party gives ("General Release", "Release of Claims")
/// is an agreement.
const PUBLISHED_RELEASES: &[&str] = &["enforcement release", "press release", "news release"];

/// Words that make a type an agreement besides "release", which also
/// names what an organization publishes ([`PUBLISHED_RELEASES`]).
const AGREEMENT_WORDS: &[&str] = &[
    "agreement",
    "contract",
    "lease",
    "statement of work",
    // Filers agreeing to file one Schedule 13D or 13G for all of them
    // (Rule 13d-1(k)): an agreement among them, whatever its title calls it.
    "joint filing",
    "terms",
    "license",
    "licence",
    "deed",
    "promissory note",
    "waiver",
];

/// Words that make a type an email.
const EMAIL_WORDS: &[&str] = &["email", "e-mail"];

/// Words that make a type a letter: correspondence written to an
/// addressee.
const LETTER_WORDS: &[&str] = &["letter", "memo", "memorandum"];

/// Parties the reply gave no role at all, of which a default that kept the
/// first is doubtful: a list - the people a meeting's minutes record, the
/// lenders a notice goes to - that nothing told apart. Two such parties are
/// as often a record's subject and the one who made it.
const MIN_ALIKE_WITHOUT_ROLE: usize = 3;

impl DocumentClass {
    /// The class of a validated document type. Families whose names contain
    /// other families' words are tested first: an addendum is an amendment
    /// before it is an agreement, a statement of work an agreement and not
    /// a statement.
    pub fn of(document_type: Option<&str>) -> Self {
        let Some(document_type) = document_type else {
            return Self::Unknown;
        };
        let lowered = document_type.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| contains_word(&lowered, word));
        let published = has(PUBLISHED_RELEASES);
        if has(&["amendment", "addendum", "modification", "change order"]) {
            Self::Amendment
        } else if has(&["notice", "notification", "claim"]) {
            Self::Notice
        } else if has(&["declarations", "explanation of benefits"]) {
            Self::Record
        } else if !has(&["statement of work"])
            && (lowered.trim() == "statement"
                || has(&[
                    "invoice",
                    "receipt",
                    "bill",
                    "bill of lading",
                    "statement of account",
                    "account statement",
                    "bank statement",
                    "billing statement",
                    "quote",
                    "quotation",
                    "estimate",
                    "purchase order",
                    "work order",
                    "sales order",
                    "packing slip",
                    "delivery",
                    "credit note",
                    "remittance",
                    "rate confirmation",
                    "price list",
                ]))
        {
            Self::Issued
        } else if has(AGREEMENT_WORDS) || (!published && has(&["release"])) {
            Self::Agreement
        } else if published {
            Self::Record
        } else if has(EMAIL_WORDS) {
            Self::Email
        } else if has(LETTER_WORDS) {
            Self::Letter
        } else if has(&[
            "form",
            "application",
            "registration",
            "intake",
            "questionnaire",
        ]) {
            Self::Form
        } else if has(&[
            "minutes",
            "report",
            "log",
            "register",
            "journal",
            "review",
            "plan",
            "presentation",
            "newsletter",
            "resolution",
            "consent",
            "certificate",
            "record",
            "summary",
            "agenda",
            "statement",
            // An insurance policy is issued to the insured, who it is for.
            "policy",
        ]) {
            Self::Record
        } else {
            Self::Unknown
        }
    }
}

/// Whether a type names a release an organization publishes
/// ([`PUBLISHED_RELEASES`]), which [`DocumentClass::of`] sorts with the
/// records.
pub(crate) fn names_a_published_release(document_type: Option<&str>) -> bool {
    document_type.is_some_and(|value| {
        let lowered = value.to_lowercase();
        PUBLISHED_RELEASES
            .iter()
            .any(|kind| contains_word(&lowered, kind))
    })
}

/// Whether `phrase` stands in `text` as whole words.
fn contains_word(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + phrase.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// A validated party as composition sees it, in the order the document
/// first names the parties.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CastMember {
    pub name: String,
    /// The role the reply gave.
    pub role: Option<PartyRole>,
    /// Whether validation found support for that role in the document.
    pub role_supported: bool,
    /// The role the reply proposed, supported or not. It never names a
    /// party by itself; it only keeps a party the reply called the customer
    /// out of an issuer's place.
    pub proposed_role: Option<PartyRole>,
}

impl CastMember {
    /// The role, when the document supports it.
    fn supported_role(&self) -> Option<PartyRole> {
        self.role.filter(|_| self.role_supported)
    }
}

/// The parties a filename names, the word joining them, and why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Relation {
    pub relation: PartyRelation,
    pub parties: Vec<String>,
    /// The rule that applied, for a reviewer and for tuning.
    pub basis: String,
    /// The relation rests on the roles the reply proposed, which the
    /// document's own wording neither supports nor contradicts: see
    /// [`relation_from_roles`]. So does a default's party named "from"
    /// because the reply called it the document's issuer or sender.
    pub on_proposed_roles: bool,
    /// No role settled the relation: a party was named by default, as the
    /// first the document names, or the one party there is, and the reply's
    /// roles may name another in its place ([`relation_from_roles`]).
    pub defaulted: bool,
    /// The rules named a party whose role nothing in the document settles,
    /// and the reply's own reading of that party speaks against the name:
    /// a provider's document "for" a party the reply called its issuer or
    /// sender, or a default that kept the first of several parties the
    /// reply gave one and the same role. Neither the document nor the reply
    /// is behind such a name, and it waits for a person; the basis says
    /// why.
    pub doubtful: bool,
}

/// The side a document is "about": the client, customer, tenant, employee,
/// borrower, licensee or buyer.
pub(crate) const SUBSTANTIVE: &[PartyRole] = &[
    PartyRole::Client,
    PartyRole::Customer,
    PartyRole::Tenant,
    PartyRole::Employee,
    PartyRole::Borrower,
    PartyRole::Licensee,
    PartyRole::Buyer,
];

/// The side a document comes from: whoever provides, lends, employs,
/// sells, issues or sends.
const PROVIDER: &[PartyRole] = &[
    PartyRole::Landlord,
    PartyRole::Lender,
    PartyRole::Employer,
    PartyRole::Seller,
    PartyRole::Contractor,
    PartyRole::Licensor,
    PartyRole::Vendor,
    PartyRole::Issuer,
    PartyRole::Sender,
];

/// Roles that name the side a document is sent or billed to.
const RECEIVING: &[PartyRole] = &[
    PartyRole::Customer,
    PartyRole::Recipient,
    PartyRole::Client,
    PartyRole::Buyer,
    PartyRole::Addressee,
    PartyRole::Tenant,
    PartyRole::Borrower,
    PartyRole::Licensee,
    PartyRole::Employee,
];

/// Roles that come in pairs, one on each side of a bilateral document.
const BILATERAL: &[(PartyRole, PartyRole)] = &[
    (PartyRole::Client, PartyRole::Contractor),
    (PartyRole::Employer, PartyRole::Employee),
    (PartyRole::Buyer, PartyRole::Seller),
    (PartyRole::Landlord, PartyRole::Tenant),
    (PartyRole::Borrower, PartyRole::Lender),
    (PartyRole::Licensor, PartyRole::Licensee),
    (PartyRole::Vendor, PartyRole::Customer),
];

/// What the document's own layout and wording say about its parties,
/// besides their roles.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RelationCues {
    /// The party an issued document's cues nominate as its issuer: a
    /// "Remit To" line with its name, a "Bill To" line with the other's (the
    /// digest pipeline's repair), or the one party at the head of its first
    /// page, before any line that names the customer. Used only when no
    /// supported role settles it.
    pub issuer: Option<usize>,
    /// Whether the document names its first two parties as its two sides:
    /// "by and between A and B".
    pub between: bool,
    /// The two sides of a case the document is filed in, as its caption
    /// names them - the one bringing it, then the one answering it - by
    /// their places in the cast.
    pub caption: Option<(usize, usize)>,
    /// The debtor of the bankruptcy case the document is filed in, as its
    /// caption names it ("In re: Delta Mills, Inc., et al., Debtors."), by
    /// its place in the cast.
    pub debtor: Option<usize>,
    /// The recipient the reply named that the document's own address block
    /// names: the first party of the cast, with no role the document
    /// supports, that the reply called its recipient or addressee and that
    /// stands in the inside address of the first page - the lines above
    /// its greeting, after its dateline when it has one, where a notice
    /// written as a letter says who it was sent to with no "To:" label -
    /// by its place in the cast.
    pub addressed: Option<usize>,
}

/// The filename's parties and joining word, from the document's class and
/// the roles validation supported.
///
/// `parties` are the validated parties in the order the document first
/// names them; `cues` what the document's layout and wording say besides
/// (see [`RelationCues`]).
///
/// A supported role decides. Where none settles the question, the roles
/// the reply gave are read in their place, and the relation says so
/// ([`Relation::on_proposed_roles`]) for the name to wait for a person.
/// Where they settle nothing either, the first party is kept with no
/// joining word ([`PartyRelation::None`]): the names are the document's,
/// and the relation is not guessed at. Validation sends such a name to a
/// person too.
pub fn relation_from_roles(
    class: DocumentClass,
    document_type: Option<&str>,
    parties: &[CastMember],
    cues: RelationCues,
) -> Relation {
    let relation = relation_from_supported_roles(class, document_type, parties, cues);
    if (relation.relation != PartyRelation::None && !relation.defaulted)
        || matches!(class, DocumentClass::Agreement | DocumentClass::Amendment)
    {
        return relation;
    }
    // The document's own wording settled nothing - no label, no defined
    // term, no letterhead names a side - and the rules above would name a
    // party with no joining word, or no party. The roles the reply gave
    // are read then, as if the document had supported them: an invoice
    // "from" the party it called the seller, a notice "for" the one it
    // called the client. Nothing in the document contradicted them - a
    // role the wording gives another way replaced the reply's above - and a
    // name that rests on them says why ([`Relation::on_proposed_roles`]),
    // so the reading can wait for a person where the rules decide it must.
    // A reply calls the sides of an invoice or a remittance "sender" and
    // "recipient" too loosely to read: the bank that carried a payment
    // sends the advice, and the customer's agency receives the invoice.
    // An issued document is read from the reply's substantive roles alone.
    let read = |role: Option<PartyRole>| match (class, role) {
        (DocumentClass::Issued, Some(PartyRole::Sender | PartyRole::Recipient)) => None,
        _ => role,
    };
    // A role the document gives a party in its own words - "Bill To" over
    // the one the reply called the vendor - replaced the reply's above.
    // Where the two disagree, the reply read the sides wrong, and nothing
    // of its reading is taken; where they agree, or the document says
    // nothing, the parties the document left without a role take the
    // reply's.
    if parties.iter().any(|party| {
        party.role.is_some() && party.proposed_role.is_some() && party.role != party.proposed_role
    }) {
        return relation;
    }
    let proposed = parties
        .iter()
        .map(|party| {
            let role = party.role.or_else(|| read(party.proposed_role));
            CastMember {
                name: party.name.clone(),
                role,
                role_supported: role.is_some(),
                proposed_role: party.proposed_role,
            }
        })
        .collect::<Vec<_>>();
    if proposed.iter().all(|party| party.role.is_none()) {
        return relation;
    }
    let fallback = relation_from_supported_roles(class, document_type, &proposed, cues);
    if fallback.relation == PartyRelation::None
        || fallback.defaulted
        || (fallback.relation == relation.relation && fallback.parties == relation.parties)
    {
        return relation;
    }
    // "To" says a notice was addressed to the party. The document shows
    // that where a label names its recipient ("To: ..."), and the rules
    // above then name it; or where the notice is written as a letter and
    // its address block, over the greeting, names the recipient the reply
    // named ([`RelationCues::addressed`]): the name then keeps "to" - a
    // notice of a mass layoff sent to the state's workforce office is not
    // for that office. A recipient only the reply named, which neither a
    // label nor such a block names, is a party the notice bears on - the
    // company a penalty notice penalizes, the firm a notice of hearing
    // names: the notice is "for" it, as a notice's one party the reply
    // called its recipient already is. Either name waits for a person, as
    // every name here does. The party named "to" here is always one the
    // document supports no role for: a recipient it supports is named by
    // the rules above, on the document's word.
    let addressed = cues.addressed.and_then(|index| parties.get(index));
    // Two kinds sort with the notices and give notice of nothing that
    // bears on their recipient. A claim is made to the party it is sent
    // to - the carrier a freight claim goes to, the insurer, the estate -
    // and is the claimant's. A type that names a letter, a memorandum or
    // an email beside the notice it gives ("Notification Letter") is
    // correspondence, written to its addressee as any letter is. Both keep
    // "to".
    let lowered = document_type.unwrap_or_default().to_lowercase();
    let made_to_its_recipient = contains_word(&lowered, "claim")
        || LETTER_WORDS
            .iter()
            .chain(EMAIL_WORDS)
            .any(|word| contains_word(&lowered, word));
    let for_its_recipient = class == DocumentClass::Notice
        && fallback.relation == PartyRelation::To
        && !made_to_its_recipient
        && !fallback
            .parties
            .iter()
            .any(|name| addressed.is_some_and(|party| party.name == *name));
    let (word, basis) = if for_its_recipient {
        (
            PartyRelation::For,
            format!("{}, for it on the reply's roles", fallback.basis),
        )
    } else {
        (
            fallback.relation,
            format!("{}, on the reply's roles", fallback.basis),
        )
    };
    Relation {
        relation: word,
        parties: fallback.parties,
        basis,
        on_proposed_roles: true,
        defaulted: false,
        doubtful: false,
    }
}

/// [`relation_from_roles`] on the roles the document supports alone.
fn relation_from_supported_roles(
    class: DocumentClass,
    document_type: Option<&str>,
    parties: &[CastMember],
    cues: RelationCues,
) -> Relation {
    let Some(first) = parties.first() else {
        return Relation {
            relation: PartyRelation::None,
            parties: Vec::new(),
            basis: "no parties".into(),
            on_proposed_roles: false,
            defaulted: false,
            doubtful: false,
        };
    };
    let with = |roles: &[PartyRole]| {
        parties.iter().find(|party| {
            party
                .supported_role()
                .is_some_and(|role| roles.contains(&role))
        })
    };
    let one = |relation: PartyRelation, party: &CastMember, basis: &str| Relation {
        relation,
        parties: vec![party.name.clone()],
        basis: format!("{}: {basis}", class.as_str()),
        on_proposed_roles: false,
        defaulted: false,
        doubtful: false,
    };
    // A party named with no role to settle it, where the reply's roles may
    // say more ([`relation_from_roles`]): a form's first party, which is as
    // often the organization whose form it is as the one filling it in,
    // and the one party of a record, which may be the one it was made for.
    // A notice naming one party is for that party, and a record's first
    // party is the one it is about, whatever the reply called them, short
    // of the document's issuer or sender (`for_by_default`).
    let by_default = |relation: PartyRelation, party: &CastMember, basis: &str| Relation {
        defaulted: true,
        ..one(relation, party, basis)
    };
    // The reply's reading of a party whose role nothing in the document
    // settles, where it called that party the document's issuer or sender:
    // it read the document as coming from the party.
    let called_its_source = |party: &CastMember| match party.proposed_role {
        Some(role @ (PartyRole::Issuer | PartyRole::Sender))
            if party.supported_role().is_none() =>
        {
            Some(role)
        }
        _ => None,
    };
    // The party a provider's document is about, "for" it though no role of
    // its own settles it. The reply's roles never replace such a name - a
    // reply calls the company an improvement notice is served on its
    // "contractor" - but a reply that called the party the document's
    // issuer or sender read the document as coming from it, which "for"
    // denies. The document's own wording names another party as the one
    // it comes from, so the reply's reading is not taken either: the name
    // stands, neither the document nor the reply is behind it, and it
    // waits for a person ([`Relation::doubtful`]).
    let for_unassigned = |party: &CastMember, basis: &str| {
        let relation = one(PartyRelation::For, party, basis);
        match called_its_source(party) {
            Some(role) => Relation {
                basis: format!(
                    "{}, though the reply called it the {}",
                    relation.basis,
                    role.as_str()
                ),
                doubtful: true,
                ..relation
            },
            None => relation,
        }
    };
    // A party a class names "for" by default alone: the one party a notice
    // names, the first a record names. No role in the document settles it,
    // and nothing in the document names another party the document comes
    // from. Where the reply called that party the document's issuer or
    // sender, the default has nothing behind it and the reply's reading is
    // all there is: a court's public notice is not for the court, nor an
    // association's newsletter for the association. The party is named
    // "from", on the reply's reading, and the name waits for a person as a
    // name that rests on the reply's roles does
    // ([`Relation::on_proposed_roles`]): a reply can call the company a
    // notice is served on its issuer too. A form's filer is no such party:
    // the one that issues a form and fills it in is the one it is for.
    let for_by_default = |party: &CastMember, basis: &str| match called_its_source(party) {
        Some(role) => Relation {
            basis: format!(
                "{}: {basis}, from it as the reply called it the {}",
                class.as_str(),
                role.as_str()
            ),
            on_proposed_roles: true,
            ..one(PartyRelation::From, party, basis)
        },
        None => one(PartyRelation::For, party, basis),
    };
    // A document that comes from a provider is about the party nothing
    // else is said of: a landlord's notice about its tenant, a lender's
    // about its borrower. `with_other` lets an explicit "other" stand as
    // that party too.
    let counterpart = |with_other: bool| {
        let provider = parties.iter().any(|party| {
            party
                .supported_role()
                .is_some_and(|role| PROVIDER.contains(&role))
        });
        if !provider {
            return None;
        }
        parties.iter().find(|party| match party.supported_role() {
            None => true,
            Some(PartyRole::Other) => with_other,
            Some(_) => false,
        })
    };
    // The party a class's default reads with: the first the document names
    // that no role sets aside as a bystander.
    let unassigned = || {
        parties
            .iter()
            .find(|party| party.supported_role().is_none())
    };
    // A default keeps the first party no role assigns - the first a record
    // names, or the one a provider's document is about beside its provider.
    // Where the reply gave another such party the very role it gave that
    // one, it told the two no further apart than the document did, and only
    // coming first chose between them: the three people a meeting's minutes
    // list, each called the client, are not the one the minutes are for,
    // whether or not a letterhead names the body that keeps them. A list of
    // [`MIN_ALIKE_WITHOUT_ROLE`] parties the reply gave no role at all is
    // as alike. The name stands, and waits for a person
    // ([`Relation::doubtful`]).
    let first_of_alike = |relation: Relation, party: &CastMember| {
        let alike = 1 + parties
            .iter()
            .filter(|other| {
                !std::ptr::eq(*other, party)
                    && other.supported_role().is_none()
                    && other.proposed_role == party.proposed_role
            })
            .count();
        let (enough, reading) = match party.proposed_role {
            Some(role) => (2, format!("the reply called the {}", role.as_str())),
            None => (MIN_ALIKE_WITHOUT_ROLE, "the reply gave no role".to_owned()),
        };
        if alike < enough {
            return relation;
        }
        Relation {
            basis: format!("{}, one of {alike} {reading}", relation.basis),
            doubtful: true,
            ..relation
        }
    };
    // The party a provider's document is about: "for" it, unless the
    // reply's own reading speaks against that ([`for_unassigned`],
    // `first_of_alike`).
    //
    // With party identity checks on ([`crate::party_identity`]), the
    // counterpart is doubtful whatever the reply said of it: it is named
    // by elimination, as the one party nothing in the document gives a
    // role, beside a provider the document does. Nothing says it is the
    // party the document is about rather than a field on it - the bank a
    // city's check register draws on, the account a statement is kept
    // under - and on real sets 1 to 11 the names it gave were as often
    // minor or really wrong as right.
    let counterpart_for = |party: &CastMember| {
        let relation = first_of_alike(for_unassigned(party, "the provider's counterpart"), party);
        if crate::party_identity::enabled() && !relation.doubtful {
            return Relation {
                basis: format!("{}, by elimination", relation.basis),
                doubtful: true,
                ..relation
            };
        }
        relation
    };
    let unresolved = || Relation {
        relation: PartyRelation::None,
        parties: vec![first.name.clone()],
        basis: format!("{}: unresolved", class.as_str()),
        on_proposed_roles: false,
        defaulted: false,
        doubtful: false,
    };
    let lowered = document_type.unwrap_or_default().to_lowercase();
    // The two sides the document itself names: "by and between A and B".
    let sides = || match parties {
        [a, b, ..] if cues.between => Some(Relation {
            relation: PartyRelation::Between,
            parties: vec![a.name.clone(), b.name.clone()],
            basis: format!("{}: by and between", class.as_str()),
            on_proposed_roles: false,
            defaulted: false,
            doubtful: false,
        }),
        _ => None,
    };
    // A court document - a notice of hearing, a motion, an order - is
    // filed under the case: between its two sides, the one bringing it
    // first. A letter or an email about the case is still correspondence,
    // and an invoice for it still comes from its issuer.
    if let Some((bringing, answering)) = cues.caption
        && !matches!(
            class,
            DocumentClass::Letter | DocumentClass::Email | DocumentClass::Issued
        )
        && let (Some(a), Some(b)) = (parties.get(bringing), parties.get(answering))
    {
        return Relation {
            relation: PartyRelation::Between,
            parties: vec![a.name.clone(), b.name.clone()],
            basis: format!("{}: the case's two sides", class.as_str()),
            on_proposed_roles: false,
            defaulted: false,
            doubtful: false,
        };
    }
    // A notice filed in a bankruptcy case is filed under the case too, and
    // a bankruptcy case has no two sides: it is its debtor's. The notice
    // is for the debtor, whoever gives it - the creditors' committee that
    // appears in the case, the creditor that sets a hearing in it, the
    // trustee that appoints the committee - and whatever role the reply
    // gave them.
    if class == DocumentClass::Notice
        && let Some(debtor) = cues.debtor.and_then(|index| parties.get(index))
    {
        return one(PartyRelation::For, debtor, "the debtor of the case");
    }
    // A type that is an agreement by "release" alone may name a release an
    // organization publishes in words [`PUBLISHED_RELEASES`] does not hold -
    // a "Media Release", an "Earnings Release" - which is about its subject,
    // not between the first two parties it names. A release a party gives
    // names its two sides ("by and between"); one whose document names none
    // is joined "between" its first two parties by their order alone, and
    // waits for a person ([`Relation::doubtful`]).
    let released_alone = class == DocumentClass::Agreement
        && contains_word(&lowered, "release")
        && !AGREEMENT_WORDS
            .iter()
            .any(|word| contains_word(&lowered, word));
    match class {
        DocumentClass::Agreement | DocumentClass::Amendment => match parties {
            [a, b, ..] if released_alone && !cues.between => Relation {
                relation: PartyRelation::Between,
                parties: vec![a.name.clone(), b.name.clone()],
                basis: format!(
                    "{}: the first two parties, of a release that names no two sides",
                    class.as_str()
                ),
                on_proposed_roles: false,
                defaulted: false,
                doubtful: true,
            },
            [a, b, ..] => Relation {
                relation: PartyRelation::Between,
                parties: vec![a.name.clone(), b.name.clone()],
                basis: format!("{}: the first two parties", class.as_str()),
                on_proposed_roles: false,
                defaulted: false,
                doubtful: false,
            },
            [only] => one(PartyRelation::With, only, "one party"),
            [] => unreachable!("an empty cast returned above"),
        },
        DocumentClass::Issued => {
            if let Some(issuer) = with(&[PartyRole::Issuer]) {
                return one(PartyRelation::From, issuer, "the issuer");
            }
            // An order is issued by the side buying - its buyer, client or
            // customer - and sent to its vendor, which never issues it.
            let order = contains_word(&lowered, "purchase order");
            if order
                && let Some(buyer) =
                    with(&[PartyRole::Buyer, PartyRole::Client, PartyRole::Customer])
            {
                return one(PartyRelation::From, buyer, "the buyer issues an order");
            }
            let issuing: &[PartyRole] = if order {
                &[PartyRole::Sender]
            } else {
                &[PartyRole::Vendor, PartyRole::Seller, PartyRole::Sender]
            };
            if let Some(seller) = with(issuing) {
                return one(PartyRelation::From, seller, "the vendor");
            }
            // Neither of the rows below reads a role, and neither may name
            // an order from its vendor either. The head of an order's page
            // holds its vendor's line as often as its buyer's letterhead
            // ("Vendor: ..." over "Ship To: ..."), and the party an order is
            // delivered to is as often the buyer's own dock as its customer.
            // A party the document calls the vendor or the seller, or that
            // the reply called so, is the side the order is sent to: it is
            // left for the rows after the two, which name no issuer - the
            // party with no joining word, or no party - and the name waits
            // for a person.
            let sent_the_order = |party: &CastMember| {
                order
                    && [party.supported_role(), party.proposed_role]
                        .into_iter()
                        .flatten()
                        .any(|role| matches!(role, PartyRole::Vendor | PartyRole::Seller))
            };
            let head = cues.issuer.and_then(|index| parties.get(index));
            if let Some(issuer) = head
                && !sent_the_order(issuer)
            {
                // With party identity checks on ([`crate::party_identity`]),
                // a party at the head that the reply called the receiving
                // side - the customer, the client - and that nothing in the
                // document gives a role, is named from the layout alone
                // against the reply's reading: the customer's contact
                // printed at the top of an invoice is no issuer. The name
                // stands and waits for a person.
                let against_the_reply = crate::party_identity::enabled()
                    && issuer.supported_role().is_none()
                    && issuer
                        .proposed_role
                        .is_some_and(|role| RECEIVING.contains(&role));
                return Relation {
                    doubtful: against_the_reply,
                    ..one(PartyRelation::From, issuer, "the issuer's cues")
                };
            }
            // A vendor set aside at the head leaves the second row no
            // issuer to name either. The party the document marks as
            // receiving may be that vendor itself - an order is addressed
            // to its vendor - or the dock beside it, and the row would name
            // whoever stands opposite as the issuer, with nothing to show
            // that party issued the order and no word that the name rests
            // on so little.
            let vendor_at_the_head = head.is_some_and(sent_the_order);
            let receiving = |party: &CastMember| {
                party
                    .supported_role()
                    .is_some_and(|role| RECEIVING.contains(&role))
            };
            if let [a, b, ..] = parties
                && !vendor_at_the_head
            {
                match (receiving(a), receiving(b)) {
                    (true, false) if !sent_the_order(b) => {
                        return one(PartyRelation::From, b, "the other side of the customer");
                    }
                    (false, true) if !sent_the_order(a) => {
                        return one(PartyRelation::From, a, "the other side of the customer");
                    }
                    _ => {}
                }
            }
            // The customer of an issued document is never its filename's
            // party: "Invoice - Quillon Ridge Bakery" reads as Quillon's
            // invoice. With no issuer to name, none is named. The parties
            // come in the order the document names them, and an issuer
            // heads its own invoice: when the first is one the reply called
            // the customer, though nothing in the document confirms it, the
            // reply named only the customer, or read the two sides the
            // wrong way round, and the first party left could be either.
            // None is named, and a person supplies the issuer.
            if first
                .proposed_role
                .is_some_and(|role| RECEIVING.contains(&role))
            {
                return Relation {
                    relation: PartyRelation::None,
                    parties: Vec::new(),
                    basis: "issued: the first party is the reply's customer".into(),
                    on_proposed_roles: false,
                    defaulted: false,
                    doubtful: false,
                };
            }
            match parties.iter().find(|party| !receiving(party)) {
                Some(party) => Relation {
                    relation: PartyRelation::None,
                    parties: vec![party.name.clone()],
                    basis: "issued: unresolved".into(),
                    on_proposed_roles: false,
                    defaulted: false,
                    doubtful: false,
                },
                None => Relation {
                    relation: PartyRelation::None,
                    parties: Vec::new(),
                    basis: "issued: only the customer is named".into(),
                    on_proposed_roles: false,
                    defaulted: false,
                    doubtful: false,
                },
            }
        }
        DocumentClass::Notice => {
            if let Some(party) = with(SUBSTANTIVE) {
                return one(PartyRelation::For, party, "the party it is about");
            }
            if let Some(party) = with(&[PartyRole::Recipient, PartyRole::Addressee]) {
                return one(PartyRelation::To, party, "the recipient");
            }
            if let Some(party) = with(&[PartyRole::Issuer, PartyRole::Sender]) {
                return one(PartyRelation::From, party, "the issuer");
            }
            if let Some(party) = counterpart(false) {
                return counterpart_for(party);
            }
            if let Some(party) = with(PROVIDER) {
                return one(PartyRelation::From, party, "the provider");
            }
            if let [a, b, ..] = parties
                && a.supported_role() == Some(PartyRole::Other)
                && b.supported_role() == Some(PartyRole::Other)
            {
                return Relation {
                    relation: PartyRelation::Between,
                    parties: vec![a.name.clone(), b.name.clone()],
                    basis: "notice: two sides".into(),
                    on_proposed_roles: false,
                    defaulted: false,
                    doubtful: false,
                };
            }
            // A notice naming one party, whose role nothing settles, is
            // for that party: a loss notice for the insured. One the reply
            // read as the party's own is from it (`for_by_default`).
            if let [only] = parties
                && only.supported_role().is_none()
            {
                return for_by_default(only, "the one party, by default");
            }
            unresolved()
        }
        DocumentClass::Letter => {
            if let Some(party) = with(&[PartyRole::Addressee, PartyRole::Recipient]) {
                return one(PartyRelation::To, party, "the addressee");
            }
            if let Some(party) = with(&[PartyRole::Sender, PartyRole::Issuer]) {
                return one(PartyRelation::From, party, "the sender");
            }
            // A letter is written to someone: the client it warns, the
            // licensee it approves, is the one it is addressed to, so a
            // "Warning Letter to Toledo Refining", never "for". A letter
            // about an employee or a borrower is still for them: the
            // relation table's gold keeps an employment letter "for" its
            // employee.
            if let Some(party) = with(&[
                PartyRole::Client,
                PartyRole::Customer,
                PartyRole::Tenant,
                PartyRole::Licensee,
                PartyRole::Buyer,
            ]) {
                return one(PartyRelation::To, party, "the party it is addressed to");
            }
            if let Some(party) = with(SUBSTANTIVE) {
                return one(PartyRelation::For, party, "the party it is about");
            }
            if let Some(party) = counterpart(false) {
                return counterpart_for(party);
            }
            if let Some(party) = with(PROVIDER) {
                return one(PartyRelation::From, party, "the provider");
            }
            unresolved()
        }
        DocumentClass::Email => {
            if let Some(party) = with(&[PartyRole::Sender]) {
                return one(PartyRelation::From, party, "the sender");
            }
            if let Some(party) = with(&[PartyRole::Addressee, PartyRole::Recipient]) {
                return one(PartyRelation::To, party, "the addressee");
            }
            if let Some(party) = with(&[PartyRole::Issuer]) {
                return one(PartyRelation::From, party, "the issuer");
            }
            unresolved()
        }
        DocumentClass::Record => {
            if parties.len() == 1 {
                return if first
                    .supported_role()
                    .is_some_and(|role| SUBSTANTIVE.contains(&role))
                {
                    one(PartyRelation::For, first, "the party it is about")
                } else {
                    by_default(PartyRelation::From, first, "one party")
                };
            }
            if let Some(party) = with(SUBSTANTIVE) {
                return one(PartyRelation::For, party, "the party it is about");
            }
            // A record is kept for the one it was made for: a policy for the
            // insured, a report or a review for its client - not "to" them,
            // which reads as correspondence. A third party whose role nothing
            // settles may be the one it is about (a certificate's insured,
            // whose holder it is sent to), and then the recipient stays "to".
            if let Some(party) = with(&[PartyRole::Recipient, PartyRole::Addressee]) {
                if unassigned().is_none() {
                    return one(PartyRelation::For, party, "the party it was made for");
                }
                return one(PartyRelation::To, party, "the recipient");
            }
            if let Some(party) = counterpart(true) {
                return counterpart_for(party);
            }
            if let Some(party) = with(&[PartyRole::Issuer, PartyRole::Sender]) {
                return one(PartyRelation::From, party, "the issuer");
            }
            // A record whose roles settle nothing is kept for the party it
            // first names: a maintenance record for the aircraft's owner,
            // a certificate for the insured. One the reply read as that
            // party's own is from it (`for_by_default`).
            match unassigned() {
                Some(party) => {
                    first_of_alike(for_by_default(party, "the first party, by default"), party)
                }
                None => unresolved(),
            }
        }
        DocumentClass::Form => {
            if let Some(relation) = sides() {
                return relation;
            }
            // A form is for the party it is filled in for: the vendor that
            // registers, the patient at intake, the employee who enrols -
            // the client of the organization whose form it is. The party
            // that sends it in is the filer only where no such party is
            // named.
            if let Some(party) = with(&[
                PartyRole::Employee,
                PartyRole::Tenant,
                PartyRole::Vendor,
                PartyRole::Customer,
                PartyRole::Client,
            ]) {
                return one(PartyRelation::For, party, "the filer");
            }
            // The organization whose form it is issues it to the party on
            // the other side, which files it; a party called the issuer
            // with no one on the other side is the filer itself.
            if let Some(party) = counterpart(false) {
                return counterpart_for(party);
            }
            if let Some(party) = with(&[PartyRole::Issuer, PartyRole::Sender]) {
                return one(PartyRelation::For, party, "the filer");
            }
            // A form whose roles settle nothing is the filing of the party
            // it first names.
            match unassigned() {
                Some(party) => first_of_alike(
                    by_default(PartyRelation::For, party, "the filer, by default"),
                    party,
                ),
                None => unresolved(),
            }
        }
        DocumentClass::Unknown => {
            for (a, b) in BILATERAL {
                if let (Some(left), Some(right)) = (with(&[*a]), with(&[*b])) {
                    return Relation {
                        relation: PartyRelation::Between,
                        parties: vec![left.name.clone(), right.name.clone()],
                        basis: "unknown: a bilateral pair".into(),
                        on_proposed_roles: false,
                        defaulted: false,
                        doubtful: false,
                    };
                }
            }
            if let Some(relation) = sides() {
                return relation;
            }
            if let Some(party) = with(&[PartyRole::Issuer]) {
                return one(PartyRelation::From, party, "the issuer");
            }
            if let Some(party) = with(&[PartyRole::Addressee]) {
                return one(PartyRelation::To, party, "the addressee");
            }
            unresolved()
        }
    }
}

/// What a description is composed from: validated facts only, in the
/// document's own spellings.
#[derive(Clone, Debug, Default)]
pub struct DescriptionFacts<'a> {
    pub class: DocumentClass,
    pub document_type: Option<&'a str>,
    pub relation: Option<&'a Relation>,
    /// Every validated party, in first-appearance order.
    pub parties: &'a [CastMember],
    /// The name a customer field gives ("Bill To: ..."), as the document
    /// writes it: who an issued document is to, when no party says.
    pub billed_to: Option<&'a str>,
    pub subject: Option<&'a str>,
    /// The identifier and the word its label gives it: `("invoice",
    /// "INV-10438")`.
    pub identifier: Option<(&'a str, &'a str)>,
    /// Whether the identifier stands on the title line with the type -
    /// "PACKING SLIP PS-311" - and reads after it: "Packing Slip PS-311".
    pub identifier_in_title: bool,
    /// An amount worth stating, and the label the document gives it:
    /// `(Some("annual fee"), "$96,000")`.
    pub amount: Option<(Option<&'a str>, &'a str)>,
    /// A key fact that is not an amount, held to the word check of what
    /// the model was shown (`every_word_stated` in `facts.rs`); it stands
    /// in for an absent subject.
    pub other_fact: Option<&'a str>,
    /// The date as the document writes it, for a description too short
    /// without it.
    pub date_surface: Option<&'a str>,
}

/// One optional part of a description, in the order parts are dropped when
/// the sentence is too long.
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
enum Part {
    PreparedBy,
    Identifier,
    Amount,
    Subject,
    SecondParty,
}

/// The one-sentence description of a document, from its validated facts.
///
/// A template per class, filled only with what validation accepted. A
/// sentence over [`MAX_DESCRIPTION_WORDS`] sheds its optional parts in a
/// fixed order - the preparer, the identifier, the subject's tail, the
/// amount, the subject, the second party - and is never cut mid-phrase. One
/// under six words gets the document's date, as the document writes it;
/// if it is still too short, validation says so, as it would of a sentence
/// the model wrote.
pub fn describe(facts: &DescriptionFacts<'_>) -> String {
    let mut dropped: Vec<Part> = Vec::new();
    let mut short_subject = false;
    loop {
        let sentence = compose(facts, &dropped, short_subject, false);
        if word_count(&sentence) <= MAX_DESCRIPTION_WORDS {
            if word_count(&sentence) < MIN_DESCRIPTION_WORDS && facts.date_surface.is_some() {
                return compose(facts, &dropped, short_subject, true);
            }
            return sentence;
        }
        // The fixed drop order: the preparer, the identifier, the subject's
        // tail, the amount, the whole subject, the second party.
        if !dropped.contains(&Part::PreparedBy) {
            dropped.push(Part::PreparedBy);
        } else if !dropped.contains(&Part::Identifier) {
            dropped.push(Part::Identifier);
        } else if !short_subject {
            short_subject = true;
        } else if !dropped.contains(&Part::Amount) {
            dropped.push(Part::Amount);
        } else if !dropped.contains(&Part::Subject) {
            dropped.push(Part::Subject);
        } else if !dropped.contains(&Part::SecondParty) {
            dropped.push(Part::SecondParty);
        } else {
            return sentence;
        }
    }
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Fills the class's template, leaving out `dropped` parts.
fn compose(
    facts: &DescriptionFacts<'_>,
    dropped: &[Part],
    short_subject: bool,
    dated: bool,
) -> String {
    let keep = |part: Part| !dropped.contains(&part);
    let kind = facts
        .document_type
        .map(clean)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Document".to_owned());
    let subject = facts
        .subject
        .map(subject_phrase)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            facts
                .other_fact
                .map(subject_phrase)
                .filter(|value| !value.is_empty())
        })
        .map(|value| {
            if short_subject {
                shorten(&value, SHORT_SUBJECT_WORDS)
            } else {
                value
            }
        })
        .filter(|_| keep(Part::Subject));
    // An amount with no label reads beside the subject it is the price of,
    // or as what the document is for; a labeled one or a total at the end.
    let amount = facts.amount.filter(|_| keep(Part::Amount));
    let beside_subject = amount.is_some_and(|(label, _)| {
        label.is_none() && facts.class != DocumentClass::Issued && subject.is_some()
    });
    let subject = match (subject, amount) {
        (Some(subject), Some((_, money))) if beside_subject => Some(format!("{subject} ({money})")),
        (subject, _) => subject,
    };
    let relation = facts.relation;
    let named = relation
        .map(|relation| relation.parties.as_slice())
        .unwrap_or_default();
    let joining = relation.map_or(PartyRelation::None, |relation| relation.relation);
    let first = named.first().map(|name| clean(name));
    // The party on the other side of a one-sided relation: the first other
    // validated party the reply placed on that side, when it did.
    let other = |roles: &[PartyRole]| {
        facts
            .parties
            .iter()
            .filter(|party| !named.contains(&party.name))
            .find(|party| party.role.is_some_and(|role| roles.contains(&role)))
            .map(|party| clean(&party.name))
            .filter(|_| keep(Part::SecondParty))
    };
    let issuer_side = || other(PROVIDER);
    let receiving_side = || other(RECEIVING);
    // The one other party, whatever role the document gives it: an issued
    // document's customer, a notice's or a letter's other side.
    let lone_other = || {
        let others = facts
            .parties
            .iter()
            .filter(|party| !named.contains(&party.name))
            .collect::<Vec<_>>();
        match others.as_slice() {
            [only] => Some(clean(&only.name)),
            _ => None,
        }
        .filter(|_| keep(Part::SecondParty))
    };

    let in_title = facts.identifier_in_title && keep(Part::Identifier);
    let mut text = match facts.identifier {
        Some((_, identifier)) if in_title => format!("{kind} {}", clean(identifier)),
        _ => kind,
    };
    let mut tail: Vec<String> = Vec::new();
    match (facts.class, joining) {
        (_, PartyRelation::Between) => {
            text.push_str(&format!(
                " between {}",
                join_two(named, keep(Part::SecondParty))
            ));
            if let Some(subject) = &subject {
                tail.push(format!(" for {subject}"));
            }
        }
        (DocumentClass::Agreement | DocumentClass::Amendment, PartyRelation::With) => {
            if let Some(first) = &first {
                text.push_str(&format!(" with {first}"));
            }
            if let Some(subject) = &subject {
                tail.push(format!(" for {subject}"));
            }
        }
        (DocumentClass::Issued, _) => {
            if joining == PartyRelation::From
                && let Some(first) = &first
            {
                text.push_str(&format!(" from {first}"));
                let billed = || {
                    facts
                        .billed_to
                        .map(clean)
                        .filter(|name: &String| name != first && keep(Part::SecondParty))
                };
                if let Some(customer) = receiving_side().or_else(lone_other).or_else(billed) {
                    text.push_str(&format!(" to {customer}"));
                }
            } else if let Some(first) = &first {
                text.push_str(&format!(" {} {first}", word_for(joining)));
            } else if let Some(customer) = receiving_side() {
                // No issuer named: the customer the document bills is
                // still who it is to.
                text.push_str(&format!(" to {customer}"));
            }
            if let Some(subject) = &subject {
                tail.push(format!(" for {subject}"));
            }
        }
        (DocumentClass::Notice | DocumentClass::Letter | DocumentClass::Email, _) => {
            let about = if facts.class == DocumentClass::Email {
                "about"
            } else {
                "regarding"
            };
            match joining {
                PartyRelation::From => {
                    if let Some(first) = &first {
                        text.push_str(&format!(" from {first}"));
                    }
                    if let Some(to) = receiving_side().or_else(lone_other) {
                        text.push_str(&format!(" to {to}"));
                    }
                }
                PartyRelation::For | PartyRelation::To => {
                    if let Some(from) = issuer_side().or_else(lone_other) {
                        text.push_str(&format!(" from {from}"));
                    }
                    if let Some(first) = &first {
                        text.push_str(&format!(" to {first}"));
                    }
                }
                _ => {
                    if let Some(first) = &first {
                        text.push_str(&format!(" {} {first}", word_for(joining)));
                        if joining == PartyRelation::None
                            && let Some(second) = lone_other()
                        {
                            text.push_str(&format!(" and {second}"));
                        }
                    }
                }
            }
            if let Some(subject) = &subject {
                tail.push(format!(" {about} {subject}"));
            }
        }
        (DocumentClass::Record, _) => {
            match joining {
                PartyRelation::For | PartyRelation::To => {
                    if let Some(first) = &first {
                        text.push_str(&format!(" for {first}"));
                    }
                }
                _ => {
                    if let Some(first) = &first {
                        text.push_str(&format!(" {} {first}", word_for(joining)));
                    }
                }
            }
            if let Some(subject) = &subject {
                tail.push(format!(" covering {subject}"));
            }
            if matches!(joining, PartyRelation::For | PartyRelation::To)
                && keep(Part::PreparedBy)
                && let Some(preparer) = issuer_side()
            {
                tail.push(format!(", prepared by {preparer}"));
            }
        }
        (DocumentClass::Form, _) => {
            if let Some(first) = &first {
                let word = if joining == PartyRelation::None {
                    word_for(joining)
                } else {
                    "for"
                };
                text.push_str(&format!(" {word} {first}"));
            }
            if joining == PartyRelation::For
                && let Some(counterparty) = facts
                    .parties
                    .iter()
                    .filter(|party| !named.contains(&party.name))
                    .map(|party| clean(&party.name))
                    .find(|_| keep(Part::SecondParty))
            {
                text.push_str(&format!(" submitted to {counterparty}"));
            }
            if let Some(subject) = &subject {
                tail.push(format!(" regarding {subject}"));
            }
        }
        _ => {
            if let Some(first) = &first {
                text.push_str(&format!(" {} {first}", word_for(joining)));
                if joining == PartyRelation::None
                    && let Some(second) = lone_other()
                {
                    text.push_str(&format!(" and {second}"));
                }
            }
            if let Some(subject) = &subject {
                tail.push(format!(" concerning {subject}"));
            }
        }
    }
    for part in tail {
        text.push_str(&part);
    }
    if keep(Part::Identifier)
        && !in_title
        && let Some((label, identifier)) = facts.identifier
    {
        text.push_str(&format!(", {label} {}", clean(identifier)));
    }
    if !beside_subject && let Some((label, amount)) = amount {
        let total = label.is_none_or(is_total_label);
        match label {
            _ if total && (facts.class == DocumentClass::Issued || label.is_some()) => {
                text.push_str(&format!(", totaling {amount}"));
            }
            None => text.push_str(&format!(", for {amount}")),
            Some(label) => text.push_str(&format!(", {label} of {amount}")),
        }
    }
    if dated && let Some(date) = facts.date_surface {
        text.push_str(&format!(", dated {}", clean(date)));
    }
    finish_sentence(text)
}

/// Whether an amount's label names a total: "Total", "Amount Due",
/// "Balance due".
fn is_total_label(label: &str) -> bool {
    let lowered = label.to_lowercase();
    [
        "total",
        "amount due",
        "balance due",
        "balance",
        "amount",
        "sum",
        "grand total",
        "net amount",
        "amount payable",
    ]
    .iter()
    .any(|word| contains_word(&lowered, word))
}

/// The word a one-sided relation reads with, and "involving" for none.
fn word_for(relation: PartyRelation) -> &'static str {
    match relation {
        PartyRelation::None => "involving",
        other => other.as_str(),
    }
}

/// "A and B", or "A" alone when the second party is dropped.
fn join_two(names: &[String], second: bool) -> String {
    match names {
        [a, b, ..] if second => format!("{} and {}", clean(a), clean(b)),
        [a, ..] => clean(a),
        [] => String::new(),
    }
}

/// A value as it reads inside a sentence: whitespace collapsed, wrapping
/// quotes and trailing punctuation gone. A period that closes an
/// abbreviation ("Inc.") stays.
fn clean(value: &str) -> String {
    let collapsed = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed
        .trim_matches(|character: char| matches!(character, '"' | '\'' | '\u{201c}' | '\u{201d}'))
        .trim_end_matches([',', ';', ':'])
        .trim();
    let trimmed = if trimmed.ends_with('.') && !ends_with_abbreviation(trimmed) {
        trimmed.trim_end_matches('.')
    } else {
        trimmed
    };
    trimmed.to_owned()
}

/// Whether a value ends on an abbreviation whose period belongs to it.
fn ends_with_abbreviation(value: &str) -> bool {
    let last = value
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    matches!(
        last.as_str(),
        "inc"
            | "co"
            | "corp"
            | "ltd"
            | "llc"
            | "l.l.c"
            | "n.a"
            | "p.c"
            | "l.p"
            | "jr"
            | "sr"
            | "no"
            | "u.s"
    ) || (last.len() == 1
        && last
            .chars()
            .all(|character| character.is_ascii_alphabetic()))
}

/// A subject as a phrase that follows a preposition: a leading
/// preposition the reply wrote is dropped ("for consulting services"), and
/// a sentence's capital on an ordinary first word is lowered.
fn subject_phrase(subject: &str) -> String {
    let mut value = clean(subject);
    for lead in [
        "for ",
        "regarding ",
        "about ",
        "concerning ",
        "covering ",
        "re: ",
        "re ",
        "subject: ",
    ] {
        if value.len() > lead.len()
            && value
                .get(..lead.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(lead))
        {
            value = value[lead.len()..].trim_start().to_owned();
            break;
        }
    }
    let mut words = value.split(' ');
    if let Some(first) = words.next()
        && is_ordinary_capitalized(first)
    {
        let mut characters = first.chars();
        let lowered = characters
            .next()
            .map(|character| {
                character
                    .to_lowercase()
                    .chain(characters)
                    .collect::<String>()
            })
            .unwrap_or_default();
        let rest = words.collect::<Vec<_>>().join(" ");
        value = if rest.is_empty() {
            lowered
        } else {
            format!("{lowered} {rest}")
        };
    }
    value
}

/// Common words a reply capitalizes only because they open its phrase.
const ORDINARY_OPENERS: &[&str] = &[
    "the",
    "a",
    "an",
    "implementation",
    "provision",
    "supply",
    "purchase",
    "sale",
    "lease",
    "rental",
    "delivery",
    "consulting",
    "services",
    "support",
    "maintenance",
    "installation",
    "renewal",
    "termination",
    "payment",
    "repayment",
    "development",
    "design",
    "construction",
    "approval",
    "annual",
    "monthly",
    "quarterly",
    "new",
    "proposed",
    "outstanding",
    "professional",
    "legal",
    "accounting",
    "audit",
    "tax",
    "insurance",
    "coverage",
    "employment",
    "distribution",
    "licensing",
    "license",
    "processing",
    "transfer",
    "assignment",
    "credit",
    "loan",
    "office",
    "retail",
    "residential",
    "commercial",
    "general",
    "work",
    "repairs",
    "repair",
    "inspection",
    "replacement",
    "freight",
    "shipment",
    "goods",
    "equipment",
    "materials",
    "products",
];

fn is_ordinary_capitalized(word: &str) -> bool {
    let mut characters = word.chars();
    let starts_upper = characters.next().is_some_and(char::is_uppercase);
    let rest_lower = characters.all(|character| !character.is_uppercase());
    starts_upper && rest_lower && ORDINARY_OPENERS.contains(&word.to_lowercase().as_str())
}

/// At most `most` words of a phrase, never ending on a word that needs one
/// after it.
fn shorten(phrase: &str, most: usize) -> String {
    let mut words = phrase.split_whitespace().take(most).collect::<Vec<_>>();
    while words.len() > 1
        && words.last().is_some_and(|word| {
            matches!(
                word.to_lowercase().trim_end_matches(','),
                "of" | "for"
                    | "and"
                    | "or"
                    | "the"
                    | "a"
                    | "an"
                    | "to"
                    | "in"
                    | "on"
                    | "at"
                    | "with"
                    | "by"
                    | "from"
            )
        })
    {
        words.pop();
    }
    words.join(" ").trim_end_matches([',', ';', ':']).to_owned()
}

/// Capitalizes the sentence's first letter and closes it with one period.
fn finish_sentence(text: String) -> String {
    let mut characters = text.chars();
    let mut sentence = match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect::<String>(),
        None => String::new(),
    };
    let sentence_trimmed = sentence
        .trim_end()
        .trim_end_matches([',', ';', ':'])
        .to_owned();
    sentence = sentence_trimmed;
    if !sentence.ends_with('.') {
        sentence.push('.');
    }
    sentence
}

/// The word an identifier's label gives it in a description: "Invoice No."
/// is an invoice number, "PO Number" an order's.
pub fn identifier_word(label: Option<&str>) -> &'static str {
    let Some(label) = label else {
        return "no.";
    };
    let lowered = label.to_lowercase();
    let has = |word: &str| contains_word(&lowered, word);
    if has("invoice") {
        "invoice"
    } else if has("po") || has("p.o") || has("purchase order") || has("order") {
        "order"
    } else if has("policy") {
        "policy"
    } else if has("loan") {
        "loan"
    } else if has("claim") {
        "claim"
    } else if has("account") || has("acct") {
        "account"
    } else if has("case") || has("docket") {
        "case"
    } else if has("quote") || has("quotation") {
        "quote"
    } else if has("receipt") {
        "receipt"
    } else if has("contract") || has("agreement") {
        "contract"
    } else if has("reference") || has("ref") {
        "reference"
    } else {
        "no."
    }
}

/// The first amount of money a key fact states - "$12,450.00", "USD
/// 1,000", "EUR 3.500,00" - verbatim.
pub fn money_in(fact: &str) -> Option<&str> {
    const SYMBOLS: &[char] = &['$', '\u{20ac}', '\u{a3}', '\u{a5}'];
    const CODES: &[&str] = &["USD", "EUR", "GBP", "CAD", "AUD", "CHF", "JPY"];
    let bytes = fact.as_bytes();
    let mut index = 0;
    while index < fact.len() {
        let rest = &fact[index..];
        let lead = if rest.starts_with(SYMBOLS) {
            rest.chars().next().map(char::len_utf8)
        } else {
            CODES
                .iter()
                .find(|code| {
                    rest.starts_with(**code)
                        && !fact[..index]
                            .chars()
                            .next_back()
                            .is_some_and(char::is_alphanumeric)
                })
                .map(|code| code.len())
        };
        if let Some(lead) = lead {
            let mut end = index + lead;
            while end < fact.len() && bytes[end] == b' ' {
                end += 1;
            }
            let digits_start = end;
            while end < fact.len()
                && (bytes[end].is_ascii_digit()
                    || (matches!(bytes[end], b',' | b'.')
                        && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)))
            {
                end += 1;
            }
            if end > digits_start {
                // "$5.2 million" is the amount, not "$5.2".
                let rest = &fact[end..];
                for scale in [" million", " billion", " thousand"] {
                    if rest
                        .get(..scale.len())
                        .is_some_and(|word| word.eq_ignore_ascii_case(scale))
                        && !rest[scale.len()..]
                            .chars()
                            .next()
                            .is_some_and(char::is_alphanumeric)
                    {
                        end += scale.len();
                        break;
                    }
                }
                return Some(&fact[index..end]);
            }
        }
        index += rest.chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// The word a labeled amount reads with outside an issued document - a
/// loan's principal, a lease's rent - or `None` for an amount nothing
/// labels as one of those.
pub fn amount_label(fact: &str) -> Option<&'static str> {
    let lowered = fact.to_lowercase();
    [
        ("purchase price", "purchase price"),
        ("principal", "principal"),
        ("commitment", "commitment"),
        ("premium", "premium"),
        ("base rent", "base rent"),
        ("rent", "rent"),
        ("base salary", "base salary"),
        ("salary", "salary"),
        ("settlement payment", "settlement payment"),
        ("retainer", "retainer"),
        ("security deposit", "security deposit"),
        ("deposit", "deposit"),
        ("fee", "fee"),
        ("price", "price"),
    ]
    .into_iter()
    .find(|(word, _)| contains_word(&lowered, word))
    .map(|(_, label)| label)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The document supported no role, so the rules name no side: the
    /// roles the reply gave are read then, and the relation says so. An
    /// agreement's sides are never read from the reply alone.
    #[test]
    fn the_replys_roles_stand_in_where_the_document_supports_none() {
        let cast = |roles: [Option<PartyRole>; 2]| {
            vec![
                CastMember {
                    name: "Quillon Ridge Bakery".into(),
                    role: None,
                    role_supported: false,
                    proposed_role: roles[0],
                },
                CastMember {
                    name: "Halvorsen Fixture Works LLC".into(),
                    role: None,
                    role_supported: false,
                    proposed_role: roles[1],
                },
            ]
        };
        let cues = RelationCues::default();
        let invoice = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &cast([Some(PartyRole::Buyer), Some(PartyRole::Seller)]),
            cues,
        );
        assert_eq!(invoice.relation, PartyRelation::From);
        assert_eq!(
            invoice.parties,
            vec!["Halvorsen Fixture Works LLC".to_owned()]
        );
        assert!(invoice.on_proposed_roles, "{}", invoice.basis);
        assert!(
            invoice.basis.ends_with("on the reply's roles"),
            "{}",
            invoice.basis
        );
        let notice = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Violation"),
            &cast([Some(PartyRole::Issuer), Some(PartyRole::Client)]),
            cues,
        );
        assert_eq!(notice.relation, PartyRelation::For);
        assert_eq!(
            notice.parties,
            vec!["Halvorsen Fixture Works LLC".to_owned()]
        );
        assert!(notice.on_proposed_roles);
        // No role proposed either: nothing to read. A sender and a
        // recipient of an issued document say too little to name its
        // issuer by.
        for roles in [
            [None, None],
            [Some(PartyRole::Recipient), Some(PartyRole::Sender)],
        ] {
            let bare =
                relation_from_roles(DocumentClass::Issued, Some("Invoice"), &cast(roles), cues);
            assert_eq!(bare.relation, PartyRelation::None, "{roles:?}");
            assert!(!bare.on_proposed_roles);
        }
        // An agreement is between its first two parties as before.
        let agreement = relation_from_roles(
            DocumentClass::Agreement,
            Some("Supply Agreement"),
            &cast([Some(PartyRole::Buyer), Some(PartyRole::Seller)]),
            cues,
        );
        assert_eq!(agreement.relation, PartyRelation::Between);
        assert!(!agreement.on_proposed_roles);
    }

    /// "To" says a notice was addressed to a party. A recipient only the
    /// reply named, with no label of the document's to say so, is the party
    /// the notice bears on: the notice is "for" it, as a notice's one party
    /// the reply called its recipient is, and the name says it rests on the
    /// reply's roles (one its address block names keeps "to": the next
    /// test). A recipient the document itself labels keeps "to" and rests
    /// on nothing of the reply's - a notice of determination sent to a
    /// filing office is not for that office - and a letter or an email is
    /// written to the addressee the reply named, as before.
    #[test]
    fn a_notice_is_for_the_party_only_the_reply_called_its_recipient() {
        let cues = RelationCues::default();
        let member =
            |name: &str, role: Option<PartyRole>, proposed: Option<PartyRole>| CastMember {
                name: name.to_owned(),
                role,
                role_supported: role.is_some(),
                proposed_role: proposed,
            };
        for receiving in [PartyRole::Recipient, PartyRole::Addressee] {
            let penalty = relation_from_roles(
                DocumentClass::Notice,
                Some("Notice of Civil Penalty Assessment"),
                &[
                    member(
                        "Meriden Department of Environmental Quality",
                        None,
                        Some(PartyRole::Issuer),
                    ),
                    member("Calder Freight LLC", None, Some(receiving)),
                ],
                cues,
            );
            assert_eq!(penalty.relation, PartyRelation::For, "{receiving:?}");
            assert_eq!(penalty.parties, vec!["Calder Freight LLC"]);
            assert!(penalty.on_proposed_roles, "{}", penalty.basis);
            assert_eq!(
                penalty.basis,
                "notice: the recipient, for it on the reply's roles"
            );
        }
        // The document's own "To:" names the office the notice was sent
        // to, whatever the reply made of the party that gives it.
        let determination = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Determination"),
            &[
                member(
                    "Office of Planning and Review",
                    Some(PartyRole::Recipient),
                    Some(PartyRole::Recipient),
                ),
                member("Harrow County", None, Some(PartyRole::Issuer)),
            ],
            cues,
        );
        assert_eq!(determination.relation, PartyRelation::To);
        assert_eq!(determination.parties, vec!["Office of Planning and Review"]);
        assert!(!determination.on_proposed_roles, "{}", determination.basis);
        assert_eq!(determination.basis, "notice: the recipient");
        // Only "to" gives way to "for". A notice the reply's roles name
        // from its issuer, or for the party it is about, keeps that word.
        let hearing = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Hearing"),
            &[
                member("Harrow County Water Court", None, Some(PartyRole::Issuer)),
                member("Odalys Brandt", None, None),
            ],
            cues,
        );
        assert_eq!(hearing.relation, PartyRelation::From);
        assert_eq!(hearing.parties, vec!["Harrow County Water Court"]);
        assert_eq!(hearing.basis, "notice: the issuer, on the reply's roles");
        let increase = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Rent Increase"),
            &[
                member(
                    "Kestrel Point Properties LLC",
                    None,
                    Some(PartyRole::Landlord),
                ),
                member("Odalys Brandt", None, Some(PartyRole::Tenant)),
            ],
            cues,
        );
        assert_eq!(increase.relation, PartyRelation::For);
        assert_eq!(increase.parties, vec!["Odalys Brandt"]);
        assert_eq!(
            increase.basis,
            "notice: the party it is about, on the reply's roles"
        );
        // A letter and an email are addressed to someone by their kind, and
        // a document of no known class is to the addressee the reply named:
        // only a notice is "for" its recipient.
        for (class, kind, receiving) in [
            (DocumentClass::Letter, "Letter", PartyRole::Recipient),
            (DocumentClass::Email, "Email", PartyRole::Recipient),
            (DocumentClass::Unknown, "Circular", PartyRole::Addressee),
        ] {
            let written = relation_from_roles(
                class,
                Some(kind),
                &[
                    member("Calder Freight LLC", None, Some(receiving)),
                    member("Odalys Brandt", None, None),
                ],
                cues,
            );
            assert_eq!(written.relation, PartyRelation::To, "{kind}");
            assert_eq!(written.parties, vec!["Calder Freight LLC"], "{kind}");
            assert!(written.on_proposed_roles, "{kind}: {}", written.basis);
            assert!(
                written.basis.ends_with(", on the reply's roles"),
                "{kind}: {}",
                written.basis
            );
        }
    }

    /// A notice written as a letter shows who it was sent to in its address
    /// block. Where that block names the recipient the reply named, the
    /// document did show an address: the notice stays "to" the party - a
    /// notice of a mass layoff sent to the state's workforce office is not
    /// for that office - and waits for a person as before, the role being
    /// the reply's. A recipient the block does not name is still the party
    /// the notice bears on.
    #[test]
    fn a_notice_stays_to_the_recipient_its_address_block_names() {
        let member = |name: &str, proposed: PartyRole| CastMember {
            name: name.to_owned(),
            role: None,
            role_supported: false,
            proposed_role: Some(proposed),
        };
        let cast = [
            member("Calder Foods LLC", PartyRole::Employer),
            member(
                "Meriden Department of Workforce Development",
                PartyRole::Recipient,
            ),
        ];
        let layoff = |addressed: Option<usize>| {
            relation_from_roles(
                DocumentClass::Notice,
                Some("Notice of Mass Layoff"),
                &cast,
                RelationCues {
                    addressed,
                    ..RelationCues::default()
                },
            )
        };
        let sent = layoff(Some(1));
        assert_eq!(sent.relation, PartyRelation::To);
        assert_eq!(
            sent.parties,
            vec!["Meriden Department of Workforce Development"]
        );
        assert!(sent.on_proposed_roles, "{}", sent.basis);
        assert_eq!(sent.basis, "notice: the recipient, on the reply's roles");
        // The block names another party, or there is none.
        for addressed in [Some(0), None] {
            let about = layoff(addressed);
            assert_eq!(about.relation, PartyRelation::For, "{addressed:?}");
            assert_eq!(
                about.parties,
                vec!["Meriden Department of Workforce Development"]
            );
            assert_eq!(
                about.basis,
                "notice: the recipient, for it on the reply's roles"
            );
        }
    }

    /// A claim is made to the party it is sent to - the carrier a freight
    /// claim goes to, the insurer, the debtor's estate - and a letter or a
    /// memorandum is written to its addressee, whatever else its title calls
    /// it: neither is "for" the recipient the reply named. Each sorts with
    /// the notices by a word of its type and keeps "to", on the reply's
    /// roles; a notice proper is for the party it bears on.
    #[test]
    fn a_claim_and_a_letter_titled_a_notice_stay_to_the_recipient_the_reply_named() {
        let member = |name: &str, proposed: PartyRole| CastMember {
            name: name.to_owned(),
            role: None,
            role_supported: false,
            proposed_role: Some(proposed),
        };
        let cast = [
            member("Hollin Brook Furniture Gallery", PartyRole::Sender),
            member("Redgate Interstate Freight Inc.", PartyRole::Recipient),
        ];
        let named = |kind: &str| {
            assert_eq!(
                DocumentClass::of(Some(kind)),
                DocumentClass::Notice,
                "{kind}"
            );
            relation_from_roles(
                DocumentClass::Notice,
                Some(kind),
                &cast,
                RelationCues::default(),
            )
        };
        for kind in [
            "Freight Claim",
            "Notice of Freight Claim",
            "Insurance Claim",
            "Expense Claim",
            "Warranty Claim",
            "Proof of Claim",
            "Grant Claim",
            "Claim Form",
            "Notification Letter",
            "Notice Letter",
            "Letter of Notification",
            "Notification Memorandum",
            "Email Notification",
        ] {
            let relation = named(kind);
            assert_eq!(relation.relation, PartyRelation::To, "{kind}");
            assert_eq!(
                relation.parties,
                vec!["Redgate Interstate Freight Inc."],
                "{kind}"
            );
            assert!(relation.on_proposed_roles, "{kind}");
            assert_eq!(
                relation.basis, "notice: the recipient, on the reply's roles",
                "{kind}"
            );
        }
        for kind in [
            "Notice of Violation",
            "Notice of Mass Layoff",
            "Notice of Hearing",
            "Notification of Award",
            "Penalty Notice",
        ] {
            let relation = named(kind);
            assert_eq!(relation.relation, PartyRelation::For, "{kind}");
            assert_eq!(
                relation.basis, "notice: the recipient, for it on the reply's roles",
                "{kind}"
            );
        }
    }

    /// A form's first party is as often the organization whose form it is
    /// as the party filling it in, and a record's one party may be the one
    /// it was made for: where the rules only named them by default, the
    /// reply's roles decide, and the name says so. A form whose issuer the
    /// document names is for the party on its other side. A notice naming
    /// one party is for that party by default - a reply that called it the
    /// issuer names the notice from it instead, on the reply's roles - and
    /// a default the reply's roles agree with stays a settled default.
    #[test]
    fn a_forms_first_party_and_a_records_one_party_give_way_to_the_replys_roles() {
        let cues = RelationCues::default();
        let member =
            |name: &str, role: Option<PartyRole>, proposed: Option<PartyRole>| CastMember {
                name: name.to_owned(),
                role,
                role_supported: role.is_some(),
                proposed_role: proposed,
            };
        let intake = relation_from_roles(
            DocumentClass::Form,
            Some("New Patient Intake Form"),
            &[
                member("Calder Way Family Medicine", None, Some(PartyRole::Sender)),
                member("Ione Kowalczyk", None, Some(PartyRole::Client)),
            ],
            cues,
        );
        assert_eq!(intake.relation, PartyRelation::For);
        assert_eq!(intake.parties, vec!["Ione Kowalczyk".to_owned()]);
        assert!(intake.on_proposed_roles, "{}", intake.basis);
        let registration = relation_from_roles(
            DocumentClass::Form,
            Some("Vendor Registration Form"),
            &[
                member(
                    "Hartwell County",
                    Some(PartyRole::Issuer),
                    Some(PartyRole::Employer),
                ),
                member("Emberglow Coatings Ltd.", None, Some(PartyRole::Client)),
            ],
            cues,
        );
        assert_eq!(registration.relation, PartyRelation::For);
        assert_eq!(
            registration.parties,
            vec!["Emberglow Coatings Ltd.".to_owned()]
        );
        assert!(!registration.on_proposed_roles, "{}", registration.basis);
        let record = relation_from_roles(
            DocumentClass::Record,
            Some("Aircraft Maintenance Record"),
            &[member(
                "Highmeadow Air Charter LLC",
                None,
                Some(PartyRole::Client),
            )],
            cues,
        );
        assert_eq!(record.relation, PartyRelation::For);
        assert!(record.on_proposed_roles, "{}", record.basis);
        let notice = relation_from_roles(
            DocumentClass::Notice,
            Some("Improvement Notice"),
            &[member(
                "Statoil (U.K.) Limited",
                None,
                Some(PartyRole::Issuer),
            )],
            cues,
        );
        assert_eq!(notice.relation, PartyRelation::From);
        assert!(notice.on_proposed_roles, "{}", notice.basis);
        assert!(!notice.doubtful, "{}", notice.basis);
        let agreed = relation_from_roles(
            DocumentClass::Form,
            Some("Benefits Enrollment Change Form"),
            &[
                member("Westbrook Kettle Brewing", None, Some(PartyRole::Employee)),
                member("Harbor Benefits Trust", None, Some(PartyRole::Issuer)),
            ],
            cues,
        );
        assert_eq!(agreed.relation, PartyRelation::For);
        assert_eq!(agreed.parties, vec!["Westbrook Kettle Brewing".to_owned()]);
        assert!(!agreed.on_proposed_roles, "{}", agreed.basis);
        assert!(!agreed.doubtful, "{}", agreed.basis);
    }

    /// A notice is for the one party it names and a record for the first no
    /// role assigns, by default alone. Where the reply called that party the
    /// document's issuer or sender, the default has nothing behind it: the
    /// party is named "from", on the reply's roles, and the name says so.
    /// Any other role the reply gave - the "contractor" an improvement
    /// notice is served on - leaves the default "for" as settled as it was.
    /// A provider's document stays for the party nothing else is said of,
    /// doubtful where the reply called that party its issuer too, since the
    /// document itself names where it comes from; a role the document
    /// supports is no default; and a form issued by the party filling it in
    /// is that party's filing.
    #[test]
    fn a_party_named_by_default_is_from_it_where_the_reply_called_it_the_issuer() {
        let cues = RelationCues::default();
        let unsupported = |name: &str, proposed: Option<PartyRole>| CastMember {
            name: name.to_owned(),
            role: None,
            role_supported: false,
            proposed_role: proposed,
        };
        // A court's public notice the reply read as the court's own, and a
        // loss notice for the insured it names, whose "for" is right.
        for (kind, name, proposed, from) in [
            (
                "Public Notice",
                "Harrow County Water Court",
                Some(PartyRole::Issuer),
                true,
            ),
            (
                "Public Notice",
                "Harrow County Water Court",
                Some(PartyRole::Sender),
                true,
            ),
            (
                "Notice of Loss",
                "Westbrook Kettle Brewing",
                Some(PartyRole::Client),
                false,
            ),
            (
                "Improvement Notice",
                "Tarnwick Offshore (U.K.) Limited",
                Some(PartyRole::Contractor),
                false,
            ),
            (
                "Notice of Loss",
                "Westbrook Kettle Brewing",
                Some(PartyRole::Recipient),
                false,
            ),
            ("Notice of Loss", "Westbrook Kettle Brewing", None, false),
        ] {
            let relation = relation_from_roles(
                DocumentClass::Notice,
                Some(kind),
                &[unsupported(name, proposed)],
                cues,
            );
            let word = if from {
                PartyRelation::From
            } else {
                PartyRelation::For
            };
            assert_eq!(relation.relation, word, "{proposed:?}");
            assert_eq!(relation.parties, vec![name]);
            assert_eq!(relation.on_proposed_roles, from, "{proposed:?}");
            assert_eq!(
                relation.basis.contains("as the reply called it"),
                from,
                "{}",
                relation.basis
            );
            assert!(!relation.doubtful, "{proposed:?}");
        }
        // A statement from the party the reply said it comes from, the
        // first the record names: the party the default would name, with
        // the reply's word, and not another party the reply's roles would
        // pick (the buyer it is "for").
        let statement = relation_from_roles(
            DocumentClass::Record,
            Some("Service Center Statement"),
            &[
                unsupported("Corvane Media Group", Some(PartyRole::Issuer)),
                unsupported("Pellham Tobacco Company", Some(PartyRole::Buyer)),
            ],
            cues,
        );
        assert_eq!(statement.relation, PartyRelation::From);
        assert_eq!(statement.parties, vec!["Corvane Media Group"]);
        assert!(statement.on_proposed_roles, "{}", statement.basis);
        assert_eq!(
            statement.basis,
            "record: the first party, by default, from it as the reply called it the issuer"
        );
        // A report "for" the party nothing else is said of, beside its
        // issuer, which the reply called the issuer too: the document
        // names where it comes from, and the counterpart stays "for",
        // doubtful.
        let report = relation_from_roles(
            DocumentClass::Record,
            Some("Annual Report"),
            &[
                CastMember {
                    name: "Rookmere Precision Castings Corporation".into(),
                    role: Some(PartyRole::Issuer),
                    role_supported: true,
                    proposed_role: Some(PartyRole::Issuer),
                },
                unsupported("Casimir Ellwood", Some(PartyRole::Sender)),
            ],
            cues,
        );
        assert_eq!(report.relation, PartyRelation::For);
        assert_eq!(report.parties, vec!["Casimir Ellwood"]);
        assert!(report.doubtful, "{}", report.basis);
        assert!(!report.on_proposed_roles, "{}", report.basis);
        assert!(
            report
                .basis
                .contains("though the reply called it the sender"),
            "{}",
            report.basis
        );
        // The reply told the first party from the second, and did not say
        // the record comes from it: the default is as settled as before.
        let settled = relation_from_roles(
            DocumentClass::Record,
            Some("Site Completion Report"),
            &[
                unsupported("Kestrel Point Developers LLC", Some(PartyRole::Client)),
                unsupported("Alder Geosciences, Inc.", Some(PartyRole::Contractor)),
            ],
            cues,
        );
        assert_eq!(settled.relation, PartyRelation::For);
        assert_eq!(settled.parties, vec!["Kestrel Point Developers LLC"]);
        assert!(!settled.doubtful, "{}", settled.basis);
        assert!(!settled.on_proposed_roles, "{}", settled.basis);
        // A notice whose issuer the document supports is from it, and
        // rests on nothing of the reply's.
        let from = relation_from_roles(
            DocumentClass::Notice,
            Some("Public Notice"),
            &cast(&[("Harrow County Water Court", Some(PartyRole::Issuer))]),
            cues,
        );
        assert_eq!(from.relation, PartyRelation::From);
        assert!(!from.doubtful, "{}", from.basis);
        assert!(!from.on_proposed_roles, "{}", from.basis);
        // A form the reply said its one party issued is that party's
        // filing, by the form's own rows.
        let form = relation_from_roles(
            DocumentClass::Form,
            Some("Annual Registration Form"),
            &[unsupported(
                "Brightwater Angling Club",
                Some(PartyRole::Issuer),
            )],
            cues,
        );
        assert_eq!(form.relation, PartyRelation::For);
        assert!(!form.doubtful, "{}", form.basis);
    }

    /// A record's default keeps the first party no role assigns, a form's
    /// the first it names, and every class's provider's counterpart the
    /// first beside its provider. Where the reply gave another such party
    /// the very role it gave that one - three attendees of a meeting each
    /// called the client - or gave a list of three no role at all, only
    /// coming first chose the name, and it says it is doubtful. A reply
    /// that told the parties apart leaves the default as it was, and a party
    /// the document's own label names is no default.
    #[test]
    fn a_default_that_kept_one_of_several_alike_is_doubtful() {
        let cues = RelationCues::default();
        let unsupported = |name: &str, proposed: Option<PartyRole>| CastMember {
            name: name.to_owned(),
            role: None,
            role_supported: false,
            proposed_role: proposed,
        };
        let record = |parties: &[CastMember]| {
            relation_from_roles(DocumentClass::Record, Some("Minutes"), parties, cues)
        };
        let attendees = record(&[
            unsupported("Odalys Brandt", Some(PartyRole::Client)),
            unsupported("Teodor Lindqvist", Some(PartyRole::Client)),
            unsupported("Maren Achterberg", Some(PartyRole::Client)),
        ]);
        assert_eq!(attendees.relation, PartyRelation::For);
        assert_eq!(attendees.parties, vec!["Odalys Brandt"]);
        assert!(attendees.doubtful, "{}", attendees.basis);
        assert!(
            attendees
                .basis
                .ends_with("one of 3 the reply called the client"),
            "{}",
            attendees.basis
        );
        // Told apart: the default is as settled as before.
        let report = record(&[
            unsupported("Kestrel Point Developers LLC", Some(PartyRole::Client)),
            unsupported("Alder Geosciences, Inc.", Some(PartyRole::Contractor)),
        ]);
        assert_eq!(report.parties, vec!["Kestrel Point Developers LLC"]);
        assert!(!report.doubtful, "{}", report.basis);
        // No role from the reply for two parties: a record's subject and
        // the one who made it, as often as not. Three it gave no role are a
        // list nothing told apart.
        let bare = record(&[
            unsupported("Odalys Brandt", None),
            unsupported("Teodor Lindqvist", None),
        ]);
        assert_eq!(bare.parties, vec!["Odalys Brandt"]);
        assert!(!bare.doubtful, "{}", bare.basis);
        let listed = record(&[
            unsupported("Odalys Brandt", None),
            unsupported("Teodor Lindqvist", None),
            unsupported("Maren Achterberg", None),
        ]);
        assert_eq!(listed.parties, vec!["Odalys Brandt"]);
        assert!(listed.doubtful, "{}", listed.basis);
        assert!(
            listed.basis.ends_with("one of 3 the reply gave no role"),
            "{}",
            listed.basis
        );
        // A body whose letterhead the document supports as the minutes'
        // issuer leaves the attendees as the provider's counterpart, and the
        // first of them is no more the one the minutes are for.
        let issuer = CastMember {
            name: "Halverston Cooperative Grocers".into(),
            role: Some(PartyRole::Issuer),
            role_supported: true,
            proposed_role: Some(PartyRole::Issuer),
        };
        let kept = record(&[
            issuer.clone(),
            unsupported("Odalys Brandt", Some(PartyRole::Client)),
            unsupported("Teodor Lindqvist", Some(PartyRole::Client)),
            unsupported("Maren Achterberg", Some(PartyRole::Client)),
        ]);
        assert_eq!(kept.relation, PartyRelation::For);
        assert_eq!(kept.parties, vec!["Odalys Brandt"]);
        assert!(kept.doubtful, "{}", kept.basis);
        assert!(
            kept.basis
                .starts_with("record: the provider's counterpart, one of 3"),
            "{}",
            kept.basis
        );
        // The provider's counterpart of every class reads the same way: a
        // landlord's notice, letter or form about the first of two people
        // the reply both called the tenant.
        let landlord = CastMember {
            name: "Harrow & Pike Estates Ltd".into(),
            role: Some(PartyRole::Landlord),
            role_supported: true,
            proposed_role: Some(PartyRole::Landlord),
        };
        for (class, kind) in [
            (DocumentClass::Notice, "Rent Review Notice"),
            (DocumentClass::Letter, "Rent Arrears Letter"),
            (DocumentClass::Form, "Tenancy Registration Form"),
        ] {
            let alike = relation_from_roles(
                class,
                Some(kind),
                &[
                    landlord.clone(),
                    unsupported("Odalys Brandt", Some(PartyRole::Tenant)),
                    unsupported("Teodor Lindqvist", Some(PartyRole::Tenant)),
                ],
                cues,
            );
            assert_eq!(alike.relation, PartyRelation::For, "{kind}");
            assert_eq!(alike.parties, vec!["Odalys Brandt"], "{kind}");
            assert!(alike.doubtful, "{kind}: {}", alike.basis);
        }
        // One client beside a contractor: the counterpart is the client, as
        // settled as before.
        let served = record(&[
            issuer.clone(),
            unsupported("Kestrel Point Developers LLC", Some(PartyRole::Client)),
            unsupported("Alder Geosciences, Inc.", Some(PartyRole::Contractor)),
        ]);
        assert_eq!(served.parties, vec!["Kestrel Point Developers LLC"]);
        assert_eq!(served.basis, "record: the provider's counterpart");
        assert!(!served.doubtful, "{}", served.basis);
        // A party the document's own label names is named by its role, and
        // the people beside it change nothing.
        let labeled = record(&[
            CastMember {
                name: "Ione Kowalczyk".into(),
                role: Some(PartyRole::Client),
                role_supported: true,
                proposed_role: Some(PartyRole::Client),
            },
            unsupported("Odalys Brandt", Some(PartyRole::Client)),
            unsupported("Teodor Lindqvist", Some(PartyRole::Client)),
        ]);
        assert_eq!(labeled.parties, vec!["Ione Kowalczyk"]);
        assert!(!labeled.doubtful, "{}", labeled.basis);
        // A form's first party, of two the reply both called the employee,
        // is its filer only by coming first.
        let form = |second: Option<PartyRole>| {
            relation_from_roles(
                DocumentClass::Form,
                Some("Benefits Enrollment Change Form"),
                &[
                    unsupported("Westbrook Kettle Brewing", Some(PartyRole::Employee)),
                    unsupported("Tamsin Okonkwo", second),
                ],
                cues,
            )
        };
        let alike = form(Some(PartyRole::Employee));
        assert_eq!(alike.relation, PartyRelation::For);
        assert_eq!(alike.parties, vec!["Westbrook Kettle Brewing"]);
        assert!(alike.doubtful, "{}", alike.basis);
        let apart = form(Some(PartyRole::Issuer));
        assert_eq!(apart.parties, vec!["Westbrook Kettle Brewing"]);
        assert!(!apart.doubtful, "{}", apart.basis);
    }

    /// A type that is an agreement by "release" alone - a "Media Release"
    /// or an "Earnings Release" an organization publishes, as well as a
    /// release a party gives - joins its first two parties "between" by
    /// their order alone where the document names no two sides, and says
    /// that it is doubtful. A release whose document names its sides "by
    /// and between", and an agreement that is one by another word, are as
    /// settled as before.
    #[test]
    fn a_release_that_names_no_two_sides_is_doubtful() {
        let parties = cast(&[
            ("Corvane Media Group", None),
            ("Pellham Tobacco Company", None),
        ]);
        let named = RelationCues {
            between: true,
            ..RelationCues::default()
        };
        for kind in [
            "Media Release",
            "Earnings Release",
            "General Release",
            "Mutual Release",
        ] {
            let class = DocumentClass::of(Some(kind));
            assert_eq!(class, DocumentClass::Agreement, "{kind}");
            let relation =
                relation_from_roles(class, Some(kind), &parties, RelationCues::default());
            assert_eq!(relation.relation, PartyRelation::Between, "{kind}");
            assert!(relation.doubtful, "{kind}: {}", relation.basis);
            let sides = relation_from_roles(class, Some(kind), &parties, named);
            assert_eq!(sides.relation, PartyRelation::Between, "{kind}");
            assert!(!sides.doubtful, "{kind}: {}", sides.basis);
        }
        for kind in [
            "Separation Agreement and General Release",
            "Settlement Agreement and Mutual Release",
            "Distribution Agreement",
        ] {
            let class = DocumentClass::of(Some(kind));
            let relation =
                relation_from_roles(class, Some(kind), &parties, RelationCues::default());
            assert_eq!(relation.relation, PartyRelation::Between, "{kind}");
            assert!(!relation.doubtful, "{kind}: {}", relation.basis);
        }
    }

    fn cast(parties: &[(&str, Option<PartyRole>)]) -> Vec<CastMember> {
        parties
            .iter()
            .map(|(name, role)| CastMember {
                name: (*name).to_owned(),
                role: *role,
                role_supported: role.is_some(),
                proposed_role: *role,
            })
            .collect()
    }

    #[test]
    fn an_order_is_from_the_side_buying_never_from_its_vendor() {
        let order = |parties: &[(&str, Option<PartyRole>)]| {
            relation_from_roles(
                DocumentClass::Issued,
                Some("Purchase Order"),
                &cast(parties),
                RelationCues::default(),
            )
        };
        let relation = order(&[
            ("Ridgewell Textiles Ltd.", Some(PartyRole::Vendor)),
            ("Thornbury Outdoor Gear Co.", Some(PartyRole::Client)),
        ]);
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Thornbury Outdoor Gear Co."]);
        // An order naming only its vendor names no issuer.
        let relation = order(&[("Ridgewell Textiles Ltd.", Some(PartyRole::Vendor))]);
        assert_ne!(relation.relation, PartyRelation::From);
        // The head of an order's page does not make its vendor the issuer:
        // the vendor's line stands there as often as the buyer's letterhead.
        // Neither a party the document calls the vendor or the seller, nor
        // one only the reply called so, is the issuer on that cue.
        let member =
            |name: &str, role: Option<PartyRole>, proposed: Option<PartyRole>| CastMember {
                name: name.to_owned(),
                role,
                role_supported: role.is_some(),
                proposed_role: proposed,
            };
        let at_the_head = RelationCues {
            issuer: Some(0),
            ..RelationCues::default()
        };
        for (role, proposed) in [
            (Some(PartyRole::Vendor), Some(PartyRole::Vendor)),
            (Some(PartyRole::Seller), None),
            (None, Some(PartyRole::Vendor)),
            (None, Some(PartyRole::Seller)),
            (Some(PartyRole::Recipient), Some(PartyRole::Vendor)),
        ] {
            let relation = relation_from_roles(
                DocumentClass::Issued,
                Some("Purchase Order"),
                &[member("Ridgewell Textiles Ltd.", role, proposed)],
                at_the_head,
            );
            assert_eq!(
                relation.relation,
                PartyRelation::None,
                "{role:?} {proposed:?}: {}",
                relation.basis
            );
        }
        // Set aside at the head, the vendor leaves the row after it no
        // issuer to name either. The party the document marks as receiving
        // may be that vendor itself - an order is addressed to its vendor -
        // or stand beside it, and nothing then shows that the party
        // opposite issued the order: it is kept with no joining word.
        let buyer = member("Thornbury Outdoor Gear Co.", None, None);
        let addressed = member(
            "Ridgewell Textiles Ltd.",
            Some(PartyRole::Recipient),
            Some(PartyRole::Vendor),
        );
        for (cast, head) in [
            (vec![addressed.clone(), buyer.clone()], 0),
            (vec![buyer.clone(), addressed.clone()], 1),
            (
                vec![
                    member("Harrow Receiving Dock", Some(PartyRole::Recipient), None),
                    buyer.clone(),
                    member("Ridgewell Textiles Ltd.", None, Some(PartyRole::Vendor)),
                ],
                2,
            ),
        ] {
            let relation = relation_from_roles(
                DocumentClass::Issued,
                Some("Purchase Order"),
                &cast,
                RelationCues {
                    issuer: Some(head),
                    ..RelationCues::default()
                },
            );
            assert_eq!(
                relation.relation,
                PartyRelation::None,
                "{head}: {}",
                relation.basis
            );
            assert_eq!(
                relation.parties,
                vec!["Thornbury Outdoor Gear Co."],
                "{head}"
            );
            assert_eq!(relation.basis, "issued: unresolved", "{head}");
        }
        // With no cue at the head, an order its document addresses to the
        // vendor is from the party on the other side, as before.
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Purchase Order"),
            &[addressed, buyer],
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Thornbury Outdoor Gear Co."]);
        assert_eq!(relation.basis, "issued: the other side of the customer");
        // Nor is the vendor the issuer as the other side of the party the
        // order is delivered to, which is as often the buyer's own dock.
        let delivered = relation_from_roles(
            DocumentClass::Issued,
            Some("Purchase Order"),
            &[
                member(
                    "Ridgewell Textiles Ltd.",
                    Some(PartyRole::Vendor),
                    Some(PartyRole::Vendor),
                ),
                member(
                    "Thornbury Outdoor Gear Co.",
                    Some(PartyRole::Recipient),
                    Some(PartyRole::Recipient),
                ),
            ],
            RelationCues::default(),
        );
        assert_eq!(delivered.relation, PartyRelation::None);
        assert_eq!(delivered.parties, vec!["Ridgewell Textiles Ltd."]);
        assert_eq!(delivered.basis, "issued: unresolved");
        // Nor where the order names the delivery party first. One the reply
        // called the recipient too heads the cast as its customer, and no
        // party is named; one only the document's label marks leaves the
        // vendor with no joining word.
        for (proposed, parties, basis) in [
            (
                Some(PartyRole::Recipient),
                vec![],
                "issued: the first party is the reply's customer",
            ),
            (None, vec!["Ridgewell Textiles Ltd."], "issued: unresolved"),
        ] {
            let delivered = relation_from_roles(
                DocumentClass::Issued,
                Some("Purchase Order"),
                &[
                    member(
                        "Thornbury Outdoor Gear Co.",
                        Some(PartyRole::Recipient),
                        proposed,
                    ),
                    member(
                        "Ridgewell Textiles Ltd.",
                        Some(PartyRole::Vendor),
                        Some(PartyRole::Vendor),
                    ),
                ],
                RelationCues::default(),
            );
            assert_eq!(delivered.relation, PartyRelation::None, "{proposed:?}");
            assert_eq!(delivered.parties, parties, "{proposed:?}");
            assert_eq!(delivered.basis, basis, "{proposed:?}");
        }
        // A party at the head that nothing calls the vendor is the order's
        // issuer on the cue, and an invoice's vendor is its issuer on the
        // cue and as the other side of its customer, whichever of the two
        // the invoice names first.
        let headed = relation_from_roles(
            DocumentClass::Issued,
            Some("Purchase Order"),
            &[member("Thornbury Outdoor Gear Co.", None, None)],
            at_the_head,
        );
        assert_eq!(headed.relation, PartyRelation::From);
        assert_eq!(headed.basis, "issued: the issuer's cues");
        let billed = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &[member(
                "Ridgewell Textiles Ltd.",
                None,
                Some(PartyRole::Vendor),
            )],
            at_the_head,
        );
        assert_eq!(billed.relation, PartyRelation::From);
        assert_eq!(billed.basis, "issued: the issuer's cues");
        let seller = member("Ridgewell Textiles Ltd.", None, Some(PartyRole::Seller));
        let customer = member(
            "Thornbury Outdoor Gear Co.",
            Some(PartyRole::Recipient),
            Some(PartyRole::Recipient),
        );
        for cast in [[seller.clone(), customer.clone()], [customer, seller]] {
            let billed = relation_from_roles(
                DocumentClass::Issued,
                Some("Invoice"),
                &cast,
                RelationCues::default(),
            );
            assert_eq!(billed.relation, PartyRelation::From, "{cast:?}");
            assert_eq!(billed.parties, vec!["Ridgewell Textiles Ltd."], "{cast:?}");
            assert_eq!(
                billed.basis, "issued: the other side of the customer",
                "{cast:?}"
            );
        }
        // An invoice is still from its vendor.
        let invoice = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &cast(&[
                ("Ridgewell Textiles Ltd.", Some(PartyRole::Vendor)),
                ("Thornbury Outdoor Gear Co.", Some(PartyRole::Client)),
            ]),
            RelationCues::default(),
        );
        assert_eq!(invoice.parties, vec!["Ridgewell Textiles Ltd."]);
    }

    #[test]
    fn the_class_of_a_type_tests_the_families_that_contain_other_families_words_first() {
        for (kind, class) in [
            ("Data Processing Addendum", DocumentClass::Amendment),
            ("Change Order", DocumentClass::Amendment),
            (
                "Second Amendment to Software License Agreement",
                DocumentClass::Amendment,
            ),
            ("Notice of Freight Claim", DocumentClass::Notice),
            ("Property Loss Notice", DocumentClass::Notice),
            (
                "Commercial Package Policy Declarations",
                DocumentClass::Record,
            ),
            ("Explanation of Benefits", DocumentClass::Record),
            ("Statement of Work", DocumentClass::Agreement),
            ("Statement of Account", DocumentClass::Issued),
            ("Account Statement", DocumentClass::Issued),
            ("Bill of Lading", DocumentClass::Issued),
            ("Carrier Rate Confirmation", DocumentClass::Issued),
            ("Price List", DocumentClass::Issued),
            ("Remittance Advice", DocumentClass::Issued),
            ("Purchase Order", DocumentClass::Issued),
            ("Promissory Note", DocumentClass::Agreement),
            (
                "Assignment and Assumption of Lease",
                DocumentClass::Agreement,
            ),
            ("Approval Email", DocumentClass::Email),
            // CUAD's Schedule 13G exhibit: an agreement among its filers.
            ("Joint Filing Statement", DocumentClass::Agreement),
            ("Joint Filing Agreement", DocumentClass::Agreement),
            ("Letter of Resignation", DocumentClass::Letter),
            ("New Patient Intake Form", DocumentClass::Form),
            ("Vendor Registration Form", DocumentClass::Form),
            ("Aircraft Maintenance Record", DocumentClass::Record),
            ("Accounts Payable Aging Summary", DocumentClass::Record),
            (
                "Action by Unanimous Written Consent of the Board of Directors",
                DocumentClass::Record,
            ),
            ("Quarterly Business Review", DocumentClass::Record),
            ("Billboard Placement Brief", DocumentClass::Unknown),
            // A release a party gives is an agreement; one an organization
            // publishes is a record of what it announces.
            ("General Release", DocumentClass::Agreement),
            ("Release of Claims", DocumentClass::Agreement),
            (
                "Separation Agreement and General Release",
                DocumentClass::Agreement,
            ),
            ("Enforcement Release", DocumentClass::Record),
            (
                "Enforcement Release: December 4, 2025",
                DocumentClass::Record,
            ),
            ("Press Release", DocumentClass::Record),
            ("News Release", DocumentClass::Record),
            (
                "Settlement Agreement and Press Release",
                DocumentClass::Agreement,
            ),
        ] {
            assert_eq!(DocumentClass::of(Some(kind)), class, "{kind}");
        }
        assert_eq!(DocumentClass::of(None), DocumentClass::Unknown);
    }

    #[test]
    fn a_record_is_for_the_one_it_was_made_for_unless_a_third_party_may_be_its_subject() {
        let review = cast(&[
            ("Harbor Analytics LLC", Some(PartyRole::Issuer)),
            (
                "Pemberly Falls Distribution Co.",
                Some(PartyRole::Recipient),
            ),
        ]);
        let relation = relation_from_roles(
            DocumentClass::Record,
            Some("Quarterly Business Review"),
            &review,
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::For);
        assert_eq!(relation.parties, vec!["Pemberly Falls Distribution Co."]);
        // A certificate is about its insured and sent to its holder.
        let certificate = cast(&[
            ("Ostergaard Roofing Contractors LLC", None),
            (
                "Hartsfield & Quail Insurance Brokers",
                Some(PartyRole::Issuer),
            ),
            (
                "Calloway Crossing Shopping Center LLC",
                Some(PartyRole::Recipient),
            ),
        ]);
        let relation = relation_from_roles(
            DocumentClass::Record,
            Some("Certificate of Liability Insurance"),
            &certificate,
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::To);
    }

    #[test]
    fn an_unsupported_role_decides_the_relation_only_as_the_replys_and_says_so() {
        let mut parties = cast(&[
            ("Halvorsen Fixture Works LLC", Some(PartyRole::Customer)),
            ("Quillon Ridge Bakery, Inc.", Some(PartyRole::Issuer)),
        ]);
        parties[1].role_supported = false;
        parties[0].role_supported = false;
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &parties,
            RelationCues::default(),
        );
        // The document supports neither role and gives none of its own:
        // the reply's are read, and the name says it rests on them.
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Quillon Ridge Bakery, Inc."]);
        assert!(relation.on_proposed_roles, "{relation:?}");
        // The other way round, the reply's issuer is still the issuer.
        let mut reversed = cast(&[
            ("Halvorsen Fixture Works LLC", Some(PartyRole::Issuer)),
            ("Quillon Ridge Bakery, Inc.", Some(PartyRole::Customer)),
        ]);
        reversed[0].role_supported = false;
        reversed[1].role_supported = false;
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &reversed,
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Halvorsen Fixture Works LLC"]);
        assert!(relation.on_proposed_roles, "{relation:?}");
        // The document's own cues settle it first, as the digest pipeline's
        // repair does, and a name they settle rests on the document.
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &parties,
            RelationCues {
                issuer: Some(0),
                ..RelationCues::default()
            },
        );
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Halvorsen Fixture Works LLC"]);
        assert!(!relation.on_proposed_roles, "{relation:?}");
    }

    #[test]
    fn a_case_files_its_court_documents_between_its_sides_but_not_its_letters() {
        let parties = cast(&[
            ("Tavistock Boatworks, Inc.", Some(PartyRole::Recipient)),
            ("Gilchrist Harbor Marine Supply, LLC", None),
        ]);
        let cues = RelationCues {
            caption: Some((1, 0)),
            ..RelationCues::default()
        };
        let relation = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Hearing"),
            &parties,
            cues,
        );
        assert_eq!(relation.relation, PartyRelation::Between);
        assert_eq!(
            relation.parties,
            vec![
                "Gilchrist Harbor Marine Supply, LLC",
                "Tavistock Boatworks, Inc."
            ]
        );
        let relation = relation_from_roles(DocumentClass::Letter, Some("Letter"), &parties, cues);
        assert_eq!(relation.relation, PartyRelation::To);
        let relation = relation_from_roles(DocumentClass::Issued, Some("Invoice"), &parties, cues);
        assert_ne!(relation.relation, PartyRelation::Between);
    }

    #[test]
    fn a_notice_in_a_bankruptcy_case_is_for_its_debtor_whoever_gives_it() {
        // The committee that appears in the case is the reply's "client",
        // and the document supports no role for the debtor.
        let mut parties = cast(&[
            ("Delta Mills, Inc.", None),
            (
                "Official Committee of Unsecured Creditors",
                Some(PartyRole::Client),
            ),
        ]);
        parties[1].role_supported = false;
        let cues = RelationCues {
            debtor: Some(0),
            ..RelationCues::default()
        };
        let relation = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Appearance"),
            &parties,
            cues,
        );
        assert_eq!(relation.relation, PartyRelation::For);
        assert_eq!(relation.parties, vec!["Delta Mills, Inc."]);
        assert!(!relation.on_proposed_roles, "{relation:?}");
        // A role the document does support for the one who gives the
        // notice does not make the notice theirs.
        let trustee = cast(&[
            ("United States Trustee", Some(PartyRole::Issuer)),
            ("Tile Outlet, Inc.", None),
        ]);
        let relation = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Appointment"),
            &trustee,
            RelationCues {
                debtor: Some(1),
                ..RelationCues::default()
            },
        );
        assert_eq!(relation.relation, PartyRelation::For);
        assert_eq!(relation.parties, vec!["Tile Outlet, Inc."]);
        // An adversary proceeding in the case has two sides, and is filed
        // between them; a letter about the case is still a letter.
        let relation = relation_from_roles(
            DocumentClass::Notice,
            Some("Notice of Hearing"),
            &parties,
            RelationCues {
                caption: Some((1, 0)),
                ..cues
            },
        );
        assert_eq!(relation.relation, PartyRelation::Between);
        let relation = relation_from_roles(DocumentClass::Letter, Some("Letter"), &parties, cues);
        assert_ne!(relation.parties, vec!["Delta Mills, Inc."]);
    }

    #[test]
    fn an_invoice_names_its_issuer_alone_and_its_description_names_both() {
        let parties = cast(&[
            ("Acme", Some(PartyRole::Issuer)),
            ("Contoso", Some(PartyRole::Customer)),
        ]);
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &parties,
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::From);
        assert_eq!(relation.parties, vec!["Acme"]);
        let description = describe(&DescriptionFacts {
            class: DocumentClass::Issued,
            document_type: Some("Invoice"),
            relation: Some(&relation),
            parties: &parties,
            subject: Some("October 2026 consulting services"),
            identifier: Some(("invoice", "INV-10438")),
            ..DescriptionFacts::default()
        });
        assert_eq!(
            description,
            "Invoice from Acme to Contoso for October 2026 consulting services, invoice INV-10438."
        );
    }

    #[test]
    fn an_agreement_reads_between_its_first_two_parties() {
        let parties = cast(&[("Acme", Some(PartyRole::Contractor)), ("Contoso", None)]);
        let relation = relation_from_roles(
            DocumentClass::Agreement,
            Some("Services Agreement"),
            &parties,
            RelationCues::default(),
        );
        assert_eq!(relation.relation, PartyRelation::Between);
        let description = describe(&DescriptionFacts {
            class: DocumentClass::Agreement,
            document_type: Some("Services Agreement"),
            relation: Some(&relation),
            parties: &parties,
            subject: Some("Implementation and support of the Orion analytics platform"),
            ..DescriptionFacts::default()
        });
        assert_eq!(
            description,
            "Services Agreement between Acme and Contoso for implementation and support of the \
             Orion analytics platform."
        );
        let alone = relation_from_roles(
            DocumentClass::Agreement,
            Some("Services Agreement"),
            &parties[..1],
            RelationCues::default(),
        );
        assert_eq!(alone.relation, PartyRelation::With);
    }

    #[test]
    fn a_long_description_drops_its_parts_in_the_fixed_order_and_is_never_cut() {
        let parties = cast(&[
            (
                "Wrenfield Restaurant Supply Company of the Greater Northern Valley Region",
                Some(PartyRole::Issuer),
            ),
            (
                "Larkspur Bistro and Catering Collective of the Lower Harbour District",
                Some(PartyRole::Customer),
            ),
        ]);
        let relation = relation_from_roles(
            DocumentClass::Issued,
            Some("Invoice"),
            &parties,
            RelationCues::default(),
        );
        let facts = DescriptionFacts {
            class: DocumentClass::Issued,
            document_type: Some("Invoice"),
            relation: Some(&relation),
            parties: &parties,
            subject: Some(
                "restaurant equipment, kitchen supplies, cleaning products, staff uniforms, table linens \
                 and weekly delivery for the spring and summer menus",
            ),
            identifier: Some(("invoice", "INV-2026-0042")),
            amount: Some((None, "$12,450.00")),
            ..DescriptionFacts::default()
        };
        let full = compose(&facts, &[], false, false);
        assert!(word_count(&full) > MAX_DESCRIPTION_WORDS, "{full}");
        let description = describe(&facts);
        assert!(
            word_count(&description) <= MAX_DESCRIPTION_WORDS,
            "{description}"
        );
        assert!(
            !description.contains("INV-2026-0042"),
            "the identifier goes before the amount: {description}"
        );
        assert!(description.contains("$12,450.00"), "{description}");
        assert!(description.ends_with('.'));
        assert!(description.contains("Larkspur"), "{description}");
    }

    #[test]
    fn a_short_description_gets_the_documents_own_date() {
        let parties = cast(&[("Rowanbrae Vineyards", Some(PartyRole::Issuer))]);
        let relation = relation_from_roles(
            DocumentClass::Record,
            Some("Harvest Log"),
            &parties,
            RelationCues::default(),
        );
        let description = describe(&DescriptionFacts {
            class: DocumentClass::Record,
            document_type: Some("Harvest Log"),
            relation: Some(&relation),
            parties: &parties,
            date_surface: Some("September 14, 2025"),
            ..DescriptionFacts::default()
        });
        assert_eq!(
            description,
            "Harvest Log from Rowanbrae Vineyards, dated September 14, 2025."
        );
    }

    #[test]
    fn money_and_identifier_labels_are_read_from_the_facts() {
        assert_eq!(
            money_in("Total due: $12,450.00 by May 1"),
            Some("$12,450.00")
        );
        assert_eq!(money_in("USD 1,000 per month"), Some("USD 1,000"));
        assert_eq!(money_in("net 30 days"), None);
        assert_eq!(
            money_in("revenue of $5.2 million in 2026"),
            Some("$5.2 million")
        );
        assert_eq!(money_in("FOCUSD 12"), None);
        assert_eq!(
            amount_label("Principal amount of $2,500,000"),
            Some("principal")
        );
        assert_eq!(amount_label("Total due"), None);
        assert_eq!(identifier_word(Some("Invoice No.")), "invoice");
        assert_eq!(identifier_word(Some("PO Number")), "order");
        assert_eq!(identifier_word(Some("Policy Number")), "policy");
        assert_eq!(identifier_word(Some("Loan No.")), "loan");
        assert_eq!(identifier_word(None), "no.");
    }

    /// With party identity checks on, a party named by elimination - the
    /// provider's counterpart - or from the head of an invoice against the
    /// reply's reading waits for a person. Off, both are named as before.
    #[test]
    fn party_identity_doubts_names_by_elimination_and_against_the_reply() {
        let cues = RelationCues::default();
        let issuer = CastMember {
            name: "City of Larkspur".into(),
            role: Some(PartyRole::Issuer),
            role_supported: true,
            proposed_role: Some(PartyRole::Issuer),
        };
        let bank = CastMember {
            name: "Harbor State Bank".into(),
            role: None,
            role_supported: false,
            proposed_role: Some(PartyRole::Recipient),
        };
        let register = || {
            relation_from_roles(
                DocumentClass::Record,
                Some("Check Register Report"),
                &[issuer.clone(), bank.clone()],
                cues,
            )
        };
        let before = register();
        assert_eq!(before.parties, vec!["Harbor State Bank"]);
        assert!(!before.doubtful, "{}", before.basis);
        let on = crate::party_identity::OnForThisThread::new();
        let after = register();
        assert_eq!(after.parties, vec!["Harbor State Bank"]);
        assert!(after.doubtful, "{}", after.basis);
        assert!(after.basis.ends_with("by elimination"), "{}", after.basis);
        drop(on);

        let contact = CastMember {
            name: "Priya Ramanathan".into(),
            role: None,
            role_supported: false,
            proposed_role: Some(PartyRole::Client),
        };
        let vendor = CastMember {
            name: "Coldwater Analytics".into(),
            role: None,
            role_supported: false,
            proposed_role: None,
        };
        let head = RelationCues {
            issuer: Some(0),
            ..RelationCues::default()
        };
        let invoice = || {
            relation_from_supported_roles(
                DocumentClass::Issued,
                Some("Invoice"),
                &[contact.clone(), vendor.clone()],
                head,
            )
        };
        assert!(!invoice().doubtful);
        let _on = crate::party_identity::OnForThisThread::new();
        let doubted = invoice();
        assert_eq!(doubted.parties, vec!["Priya Ramanathan"]);
        assert!(doubted.doubtful, "{}", doubted.basis);
    }
}
