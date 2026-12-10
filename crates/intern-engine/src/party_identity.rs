//! Party identity checks: whether the party a name is filed under is one
//! whole, identifiable organization or person that the document puts on a
//! side, and not a part of one, a body named by its kind alone, or a party
//! reached only by elimination or against the reply's own reading.
//!
//! Off by default while it waits for a held-out test. The bench turns it
//! on with `intern-bench run --party-identity`; the app does not yet.
//! The checks live where the name is made: the inside address
//! (`facts::addressee_organization`), the relation (`compose`) and the
//! party reasons (`facts::validate_facts_at`).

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
