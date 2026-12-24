//! # Read: read leaves
//!
//! ## Contract
//!
//! - `MUST` keep the provider read operations (`ReadFile`, `ReadDirectory`,
//!   `Stat`, `StatFromIStat`, `StatJson`, `ReadTimeoutMilliseconds`) under the
//!   `Operations` category and the reply decoding leaves (`DecodeBytes`,
//!   `DirectoryEntries`, `TypeFromBits`) under the `Values` category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! ## Categories
//!
//! - `Operations` groups the provider read operations: `ReadFile`,
//!   `ReadDirectory`, `Stat`, `StatFromIStat`, `StatJson` and
//!   `ReadTimeoutMilliseconds`.
//! - `Values` groups the reply decoding leaves: `DecodeBytes`,
//!   `DirectoryEntries` and `TypeFromBits`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Read::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Operations;

pub mod Values;

pub use Operations::*;

pub use Values::*;
