//! # Track::Declaration::Claims: the effect-claim table, read from its declaration
//!
//! ## Contract
//!
//! - `Table::Type`: domain name to the ordered `(method, kind)` rows that
//!   domain claims.
//! - `Fn::Fn(Source) -> Result<Table::Type, String>`: finds the `Rows` const,
//!   requires a literal array or the compact `STRINGS` +
//!   `ROW_DOMAIN`/`ROW_METHOD`/`ROW_KIND` columns decoded by `Build_Rows`,
//!   and returns the rows grouped by domain in source order.
//! - `MUST` keep only the kinds `Exact`, `Prefix`, `Suffix` and `Gate`, and
//!   refuse any other kind naming the domain and method (mechanism: `match`).
//! - Refuses a missing `Rows` const, a value that is not an array or compact
//!   table, a row that is not a string triple and a duplicate
//!   `(domain, method, kind)` row by returning `Err` (mechanism: `Result` and
//!   `match`).
//!
//! ## Limits
//!
//! - Does not validate that the kinds agree with the generated `Claims`,
//!   `Kinds` and `Matches` functions; the derivation reads `Rows` as the one
//!   authority.
//! - Does not check the const's type or visibility, and the first `Rows` const
//!   found wins.
//!
//! Because: the dispatcher's `Matches` predicates now delegate to
//! `EffectClaims`, so the derived model must read the same table to keep the
//! predicate, the handler arms and the findings in step.
//!
//! Implementation detail: `Constant` and `Text` are private and used by `Fn`
//! alone.

pub mod Table;

pub mod Fn;

pub mod Constant;

pub mod Text;
