//! # Track: the dispatcher derived from its own source
//!
//! ## Contract
//!
//! - `Path::Dispatcher::Const`: the `Try!`/`TryDeclining!` sequence, relative
//!   to Mountain's root.
//! - `Path::DomainRoot::Const`: the domain directory, relative to Mountain's
//!   root; each step `<Name>` is read from `<Name>/Matches.rs`,
//!   `<Name>/CreateEffect.rs`, and `<Name>/Declining.rs` when it exists.
//! - `Path::Registration::Const`: the generated language-feature surface file holding the registration table,
//!   relative to Mountain's root.
//! - `Path::RegistrationMatches::Const`: the `LanguageFeatures` predicate leaf,
//!   relative to Mountain's root.
//! - `Path::Claims::Const`: the generated effect-claim table, relative to
//!   Mountain's root; the `Matches` predicates delegate to it, so it is a
//!   derivation input.
//! - `MUST` declare its children and own no derivation of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Pipeline::Derive` owns the
//!   model, `Pipeline::Generate` its lowering and `Pipeline::Emit` the single
//!   build-script entry.
//!
//! Schema index: this file declares its categories and owns only the path
//! constants above.

pub mod Path;

pub mod Syntax;

pub mod Declaration;

pub mod Predicate;

pub mod Model;

pub mod Pipeline;
