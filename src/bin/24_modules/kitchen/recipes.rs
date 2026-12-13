// This file is the `kitchen::recipes` module.

pub fn todays_special() -> String {
    // `super` = the parent module (`kitchen`).
    // `salt` is private in `kitchen`, but we are its child, so it's OK.
    format!("pasta with {}", super::salt())
}

pub fn full_menu() -> String {
    // `crate` = the root of this program (`main.rs`).
    // So `crate::greetings` reaches the `greetings` module from anywhere.
    format!("{} Today: {}", crate::greetings::hello("guest"), todays_special())
}
