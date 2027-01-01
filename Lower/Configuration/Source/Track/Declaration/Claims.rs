//! # Track::Declaration::Claims: the upstream effect-claim table shape
//!
//! ## Contract
//!
//! - `Table::ClaimsTable`: domain name to the ordered `(method, kind)` rows that
//!   domain claims; the rows themselves come from the canonical
//!   `Store::Upstream::EffectClaim` store read by `Track::Pipeline::Derive`.
//!
//! ## Limits
//!
//! - Holds only the table type alias; no source parser exists because the
//!   legacy generated claims file is retired.

pub mod Table;
