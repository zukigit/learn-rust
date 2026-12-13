// The `kitchen` module lives in this file.
// It has a CHILD module `recipes`, which lives in `kitchen/recipes.rs`.
//
//   main.rs              -> mod kitchen;
//   kitchen.rs           -> pub mod recipes;
//   kitchen/recipes.rs   -> the `recipes` module
pub mod recipes;

pub struct Chef {
    pub name: String,
}

impl Chef {
    pub fn new(name: &str) -> Chef {
        Chef { name: name.to_string() }
    }

    pub fn cook(&self) -> String {
        // Call into the child module.
        format!("{} cooks {}", self.name, recipes::todays_special())
    }
}

// Private to `kitchen`, but its child `recipes` can still use it
// (child modules can see their parent's private items).
fn salt() -> &'static str {
    "a pinch of salt"
}
