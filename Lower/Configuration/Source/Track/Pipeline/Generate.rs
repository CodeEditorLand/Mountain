//! # Track::Pipeline::Generate: the record as ordinary Rust
//!
//! ## Contract
//!
//! - `Fn::Fn(Model) -> Result<String, String>`: lowers one record into
//!   formatted Rust source exposing `Order`, `Declining`, `Predicate`,
//!   `Provider`, `Finding`, `Realization` and `Delegate`.
//! - `MUST` parse the generated tokens and pretty-print them; generated Rust
//!   that does not parse is returned as `Err` (mechanism: `syn::parse2` +
//!   `Result`).
//! - `MUST` emit one provider row per registration row, with `_ => None` for
//!   any other wire, so a wire the table does not hold is not registered.
//!
//! ## Limits
//!
//! - Does not compare the generated functions with any handwritten counterpart.
//! - The generated source assumes `Common::LanguageFeature::DTO::ProviderType`
//!   and `crate::Track::Predicate::Enum` resolve at its include site.
//!
//! Implementation detail: `Form` is private and used by `Fn` alone.

pub mod Fn;

pub mod Form;
