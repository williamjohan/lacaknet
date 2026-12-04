//! UI language for text produced by the backend (verdicts, errors, notifications).
//! The frontend calls `set_lang` at start-up and whenever the user switches.

use std::sync::atomic::{AtomicBool, Ordering};

static EN: AtomicBool = AtomicBool::new(false);

pub fn set_en(on: bool) {
    EN.store(on, Ordering::Relaxed);
}

pub fn en() -> bool {
    EN.load(Ordering::Relaxed)
}

/// `tr!("Indonesian {x}", "English {x}", args...)` → String in the current language.
#[macro_export]
macro_rules! tr {
    ($id:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::en() { format!($en $(, $arg)*) } else { format!($id $(, $arg)*) }
    };
}
