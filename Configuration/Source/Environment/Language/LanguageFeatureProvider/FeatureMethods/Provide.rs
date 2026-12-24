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

pub mod Code;

pub mod Completion;

pub mod Document;

pub mod Navigation;

pub use Code::*;

pub use Completion::*;

pub use Document::*;

pub use Navigation::*;
