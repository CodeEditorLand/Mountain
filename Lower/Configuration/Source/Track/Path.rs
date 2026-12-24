//! # Track::Path: the source paths the derivation reads
//!
//! ## Contract
//!
//! - Declares `Dispatcher`, `DomainRoot`, `Registration`, `RegistrationMatches`
//!   and `Claims`, each a `Const` relative to Mountain's root.
//! - `Registration` and `RegistrationMatches` point at the `LanguageFeatures`
//!   leaves (`Registration.rs` and `Matches.rs`), not the domain router.
//! - `MUST NOT` hold a definition of its own: this is a category index.

pub mod Dispatcher;

pub mod DomainRoot;

pub mod Registration;

pub mod RegistrationMatches;

pub mod Claims;
