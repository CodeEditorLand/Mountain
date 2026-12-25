//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Key: keybinding key-expression helpers
//!
//! ## Contract
//!
//! - `SpecificityOf::Fn(<Expression>) -> u32`: counts leaf terms for conflict
//!   precedence.
//! - `NormalizeKeyExpression::Fn(<Expression>) -> String`: lowercases, aliases
//!   modifiers to `ctrl`/`shift`/`alt`/`cmd`, orders them `ctrl shift alt cmd`
//!   and joins chord strokes with single spaces.

#[path = "Key/NormalizeKeyExpression.rs"]
pub mod NormalizeKeyExpression;

#[path = "Key/SpecificityOf.rs"]
pub mod SpecificityOf;
