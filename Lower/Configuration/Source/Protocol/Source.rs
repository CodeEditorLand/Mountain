//! # Protocol::Source: the declarations read from the source tree
//!
//! ## Contract
//!
//! - Declares the source readers: `Feature`, `FileType`, `Literal`, `Policy`
//!   and `Priority`.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Feature;

pub mod FileType;

pub mod Literal;

pub mod Policy;

pub mod Priority;
