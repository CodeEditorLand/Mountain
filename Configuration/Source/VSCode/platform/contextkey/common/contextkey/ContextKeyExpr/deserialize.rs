//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize: when-clause parsing and evaluation
//!
//! ## Contract
//!
//! - `Parse::Fn(<Source>) -> Result<Contract::WhenExpression::Enum, String>`:
//!   parses a when clause with precedence `||` < `&&` < unary `!`, parentheses,
//!   comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`), regex `=~ /pattern/flags`
//!   (`i` only) and `in`/`not in`; an empty clause parses as `True`.
//! - `Evaluate::Fn(<Expression>, <Context>) -> bool`: evaluates against a JSON
//!   context snapshot; missing keys behave as `undefined`.
//! - `Evaluate::EvaluateClause::Fn(<Clause>, <Context>) -> bool`: an absent
//!   clause is `true`; an unparseable clause is `false`.
//! - `Key::SpecificityOf::Fn(<Expression>) -> u32`: counts leaf terms for
//!   conflict precedence.
//! - `Key::NormalizeKeyExpression::Fn(<Expression>) -> String`: lowercases,
//!   aliases modifiers to `ctrl`/`shift`/`alt`/`cmd`, orders them `ctrl shift
//!   alt cmd` and joins chord strokes with single spaces.
//! - `Surface::Const`:
//!   `VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`
//!   (upstream counterpart: `vs/platform/contextkey/common/contextkey.ts`
//!   `ContextKeyExpr.deserialize` / `evaluate`; `SpecificityOf` and
//!   `NormalizeKeyExpression` are Land keybinding helpers).
//! - Refuses a malformed clause with `Err(String)` from `Parse::Fn` (mechanism:
//!   `Result`); unsupported regex flags are ignored (mechanism: tokenizer only
//!   checks `i`); an invalid regex evaluates to `false` (mechanism: `Option`
//!   from `regex::Regex::new`).
//!
//! ## Limits
//!
//! - Does not support regex flags other than `i`, non-literal operands or
//!   literal array/object values.
//! - `==`/`!=` compare string-coerced values; a missing key equals `undefined`,
//!   `false` or the empty string.
//! - The compiled-regex cache is unbounded and process-wide; compile failures
//!   are not cached.

#[path = "deserialize/Contract.rs"]
pub mod Contract;

#[path = "deserialize/Evaluate.rs"]
pub mod Evaluate;

#[path = "deserialize/Key.rs"]
pub mod Key;

#[path = "deserialize/Parse.rs"]
pub mod Parse;

#[path = "deserialize/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "deserialize/Test.rs"]
mod Test;
