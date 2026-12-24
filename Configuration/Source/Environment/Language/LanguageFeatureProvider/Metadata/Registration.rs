//! # Registration: registration leaves
//!
//! ## Contract
//!
//! - `MUST` keep the option parsing leaves (`ArgumentAt`, `ArgumentsOf`,
//!   `MetadataObjectOf`, `OptionsOf`, `StringsOf`) under the `Parsing` category
//!   and the aggregation leaves (`NumberOf`, `RegistrationMetadata`,
//!   `SignatureMetadataOf`, `TriggerCharactersOf`) under the `Aggregation`
//!   category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! ## Categories
//!
//! - `Parsing` groups the option parsing leaves: `ArgumentAt`, `ArgumentsOf`,
//!   `MetadataObjectOf`, `OptionsOf` and `StringsOf`.
//! - `Aggregation` groups the aggregation leaves: `NumberOf`,
//!   `RegistrationMetadata`, `SignatureMetadataOf` and `TriggerCharactersOf`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Registration::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Parsing;

pub mod Aggregation;

pub use Parsing::*;

pub use Aggregation::*;
