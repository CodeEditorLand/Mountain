//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide: provider operation leaves
//!
//! ## Contract
//!
//! - Declares the `Provide*` operation categories: `Code`, `Completion`,
//!   `Document` and `Navigation`; each category owns one leaf per operation.
//! - Re-exports the leaves so `FeatureMethods::Provide*` paths stay stable.
//!
//! ## Limits
//!
//! - Nothing at this level: category router; the children own each operation.

#[path = "Provide/Code.rs"]
pub mod Code;

#[path = "Provide/Completion.rs"]
pub mod Completion;

#[path = "Provide/Document.rs"]
pub mod Document;

#[path = "Provide/Navigation.rs"]
pub mod Navigation;

pub use Code::*;

pub use Completion::*;

pub use Document::*;

pub use Navigation::*;
