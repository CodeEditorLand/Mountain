//! # CreateEffectForRequest::LanguageFeatures::Support::Shapes: wire-shape normalisers
//!
//! ## Contract
//!
//! - `SelectorOf::Fn`: normalises a selector value into the shape
//!   `ProviderLookup` matches.
//! - `UrlOf::Fn`: reads a URI-shaped value into a parseable URL.
//! - `PositionOf::Fn`: reads a zero-based or one-based position into the
//!   zero-based DTO position.
//! - `HierarchyItemOf::Fn`: builds the hierarchy item DTO from either the
//!   positional or named shape.
//! - `JsonOf::Fn`: serialises a provider outcome, mapping `Ok(None)` to `null`
//!   and `Err` to the effect error string.
//!
//! ## Limits
//!
//! - This router holds no logic; each child leaf owns one normaliser.

pub mod SelectorOf;

pub mod PositionOf;

pub mod HierarchyItemOf;

pub mod UrlOf;

pub mod JsonOf;
