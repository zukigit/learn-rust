// This file is the `kitchen::recipes` module.

pub fn todays_special() -> String {
    // `super` = the parent module (`kitchen`).
    // `salt` is private in `kitchen`, but we are its child, so it's OK.
    format!("pasta with {}", super::salt())
}

// `pub(super)`: visible only to the PARENT module (`kitchen`).
pub(super) fn prep() -> &'static str {
    "washing vegetables"
}

// `pub(crate)`: visible anywhere in this program, but not to other crates.
pub(crate) fn menu() -> String {
    // `crate` = the root of this program (`main.rs`).
    format!("Welcome to {}! Today: {}", crate::shop::NAME, todays_special())
}
