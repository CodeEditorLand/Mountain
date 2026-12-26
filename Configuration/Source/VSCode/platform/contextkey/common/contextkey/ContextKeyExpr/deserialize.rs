//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize: when-clause parsing, normalization, evaluation and algebra
//!
//! ## Contract
//!
//! - `Parse::Fn(<Source>) -> Result<Contract::WhenExpression::Enum, String>`:
//!   parses a when clause with precedence `||` < `&&` < unary `!`, parentheses,
//!   comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`), regex `=~ /pattern/flags`
//!   (`i`/`m`/`s`) and `in`/`not in`; an empty clause parses as `True`. The
//!   result is normalized exactly like VS Code's `ContextKeyExpr.deserialize`
//!   (see `Normalize::Fn`).
//! - `Evaluate::Fn(<Expression>, <Context>) -> bool`: evaluates against a JSON
//!   context snapshot with VS Code semantics; missing keys behave as
//!   `undefined`.
//! - `Evaluate::EvaluateClause::Fn(<Clause>, <Context>) -> bool`: an absent
//!   clause is `true`; an unparseable clause is `false`.
//! - `Normalize::Fn(<Expression>) -> Expression`: folds constants, flattens,
//!   sorts and deduplicates `And`/`Or`, distributes `Or` out of `And` and
//!   pushes `Not` to leaves.
//! - `Serialize::Fn(<Expression>) -> String`: canonical `serialize()` text (`a
//!   && b || c`, `key == 'value'`, `!(key =~ /pattern/flags)`, ...).
//! - `Negate::Fn(<Expression>) -> Expression`: normalized logical negation (De
//!   Morgan plus distribution, comparison operators flipped).
//! - `Implies::Fn(P, Q) -> bool`: VS Code's provable implication.
//! - `Compare::{Cmp, Equals}`: VS Code's expression ordering and structural
//!   equality.
//! - `Key::SpecificityOf::Fn(<Expression>) -> u32`: counts leaf terms for
//!   conflict precedence.
//! - `Key::NormalizeKeyExpression::Fn(<Expression>) -> String`: lowercases,
//!   aliases modifiers to `ctrl`/`shift`/`alt`/`cmd`, orders them `ctrl shift
//!   alt cmd` and joins chord strokes with single spaces.
//! - `Surface::Const`:
//!   `VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`
//!   (upstream counterpart: `vs/platform/contextkey/common/contextkey.ts`
//!   `ContextKeyExpr.deserialize` / `evaluate` / `serialize` / `negate` /
//!   `implies`; `SpecificityOf` and `NormalizeKeyExpression` are Land
//!   keybinding helpers).
//! - Refuses a malformed clause with `Err(String)` from `Parse::Fn` (mechanism:
//!   `Result`); an invalid regex evaluates to `false` (mechanism: `Option` from
//!   `regex::Regex::new`).
//!
//! ## Limits
//!
//! - Rust `regex` lacks backreferences and look-around; such patterns compile
//!   to `None` and evaluate `false`. `g`/`y`/`u` regex flags have no Rust-regex
//!   equivalent and are dropped (`i`/`m`/`s` are kept).
//! - Constant platform keys (`isMac`, `isWindows`, ...) are not substituted at
//!   parse time; they evaluate against the runtime context snapshot.
//! - A blank clause parses as `True` (Land's existing contract), whereas VS
//!   Code's `deserialize('')` reports an empty-expression parse error.
//! - The compiled-regex cache is unbounded and process-wide; compile failures
//!   are not cached.

#[path = "deserialize/Compare.rs"]
pub mod Compare;

#[path = "deserialize/Contract.rs"]
pub mod Contract;

#[path = "deserialize/Evaluate.rs"]
pub mod Evaluate;

#[path = "deserialize/Implies.rs"]
pub mod Implies;

#[path = "deserialize/Key.rs"]
pub mod Key;

#[path = "deserialize/Negate.rs"]
pub mod Negate;

#[path = "deserialize/Normalize.rs"]
pub mod Normalize;

#[path = "deserialize/Parse.rs"]
pub mod Parse;

#[path = "deserialize/Serialize.rs"]
pub mod Serialize;

#[path = "deserialize/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "deserialize/Test.rs"]
mod Test;
