//! # LibraryMountain::FactTable::Contract: the FactTable trait and generic queries
//!
//! ## Contract
//!
//! - `Trait::FactTableContract`: `const NAME`, `type Row` and `rows() -> &'static
//!   [Self::Row]`.
//! - `Rows::Fn::<Table>()`, `Walk::Fn::<Table>(Visit)`, `Find::Fn::<Table>(Key,
//!   Key_Of)`, `Contains::Fn::<Table>(Key, Key_Of)` and `Count::Fn::<Table>()`:
//!   generic row slice, iteration, key lookup, membership and count.
//! - `MUST` borrow every row from its generated store; only the adapters for
//!   the const-only generated files (`Constants`, `TauriConfig`, `Lifecycle`)
//!   list names, and their values are the generated constants.
//! - Refuses a missing key with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `Find` scans linearly and uses the caller's key accessor; a table has no
//!   default key (callers pass `Row.Path`, `Row.Name` or `Row.0`).
//! - No caching: each call reads the store slice directly.
//! - Nothing at this level: declaration file; the children own the trait and
//!   each query.

pub mod Contains;

pub mod Count;

pub mod Find;

pub mod Rows;

pub mod Trait;

pub mod Walk;
