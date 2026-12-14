// This file is the `kitchen` module.
// `pub mod recipes;` loads its CHILD module from `kitchen/recipes.rs`.
pub mod recipes;

pub struct Chef {
    pub name: String,
}

impl Chef {
    pub fn new(name: &str) -> Chef {
        Chef { name: name.to_string() }
    }

    pub fn cook(&self) -> String {
        // `prep` is `pub(super)`: we are the parent, so we can call it.
        format!("{} is {}, then cooks {}", self.name, recipes::prep(), recipes::todays_special())
    }
}

// Private to `kitchen`, but its child `recipes` can still use it.
fn salt() -> &'static str {
    "a pinch of salt"
}
