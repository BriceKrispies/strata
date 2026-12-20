//! The proof-obligation table: each property Strata claims, the Lean theorems that prove it for
//! the abstract model, the Rust tests that exercise it on the real kernel, and what is assumed.

use crate::evidence::Class;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obligation {
    pub id: String,
    /// The property in plain words.
    pub property: String,
    /// What exactly the Lean theorems say, in one sentence.
    pub statement: String,
    pub theorems: Vec<String>,
    /// Rust tests that check the corresponding behaviour of the production kernel.
    pub rust_tests: Vec<String>,
    /// What the proof does not cover.
    pub limits: String,
    pub class: Class,
}

/// Every obligation, in the order of the four required properties.
pub fn all() -> Vec<Obligation> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmv_app::nm_export_obligations__all(crate::nm_bridge::to(&()))
    }))
}

/// The assumptions every proof here rests on.
pub fn assumptions() -> Vec<&'static str> {
    vec![
        "The object of every theorem is the abstract model in lean/Strata/Model.lean, not the Rust source.",
        "The model has one object type per tenant, three scalar value kinds, references between records of that type, unique fields and composite constraints, and no constraints, workflows, queries or events.",
        "The model's update replaces a record's fields; the kernel's update is a patch. They coincide when the patch names every field, which is how the fixtures use it.",
        "Correspondence between model and kernel is supported by running both on the same generated scenarios, and by review. It is evidence, not proof.",
        "Lean's own kernel and its three standard axioms (propext, Classical.choice, Quot.sound) are trusted.",
    ]
}
