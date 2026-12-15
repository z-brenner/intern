//! Party direction checks: whether a party read as a document's issuer or
//! sender by where it stands on the first page - its letterhead - stands
//! there as the sender at all, or as the one the document is written to or
//! about.
//!
//! A letterhead is a few short lines at the top of the first page, and the
//! engine reads an organization alone there as the side the document comes
//! from ([`crate::facts`]). Two other blocks stand in the same place:
//!
//! - a letter's inside address, when the letterhead is a picture the text
//!   layer does not hold: "Cllr. Rob Stewart / Swansea Council" over "Dear
//!   Councillor Stewart" is who the letter is to;
//! - a decision's caption, under its title: "Order F25-34 / CITY OF
//!   VANCOUVER / D. Hans Hwang, Adjudicator" names the public body the
//!   order is about, not the office that issues it.
//!
//! With the checks on, neither block supports its party as the issuer or
//! sender. The party keeps whatever else the document says of it: an inside
//! address the salutation greets makes it the addressee, by the rule that
//! already reads inside addresses; a caption leaves it with no role, and
//! the name waits for a person.
//!
//! Off by default in the engine. The app turns it on at launch
//! (`PARTY_DIRECTION_CHECKS` in `src-tauri/src/lib.rs`); the bench turns
//! it on with `intern-bench run --party-direction`.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// A test's own switch, for its thread alone: tests run side by side,
    /// and one turning the checks on must not change another's reading.
    static ON_THIS_THREAD: Cell<bool> = const { Cell::new(false) };
}

/// Turn the checks on or off for the whole process.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Whether the checks are on.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed) || ON_THIS_THREAD.with(Cell::get)
}

/// Turns the checks on for the current thread until dropped.
#[cfg(test)]
pub(crate) struct OnForThisThread;

#[cfg(test)]
impl OnForThisThread {
    pub(crate) fn new() -> Self {
        ON_THIS_THREAD.with(|on| on.set(true));
        Self
    }
}

#[cfg(test)]
impl Drop for OnForThisThread {
    fn drop(&mut self) {
        ON_THIS_THREAD.with(|on| on.set(false));
    }
}
