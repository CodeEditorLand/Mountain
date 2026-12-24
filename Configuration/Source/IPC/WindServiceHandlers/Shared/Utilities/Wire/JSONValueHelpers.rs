//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers: coercers
//!
//! ## Contract
//!
//! - `Text::Fn::Fn(&Value) -> Option<String>`: reads a string, else the
//!   `external` field, else the `path` field.
//! - `Text::ArgStr::Fn(&[Value], usize) -> &str`, `Text::ArgString::Fn`,
//!   `Text::ArgStringOr::Fn`: read a string at the index, defaulting to `""`
//!   or the given default.
//! - `Flag::ArgVal::Fn(&[Value], usize) -> Value`: clones the value at the
//!   index, or `Value::Null`.
//! - `Number::ArgU64::Fn`, `Number::ArgU64Or::Fn`, `Number::ArgI64::Fn`,
//!   `Number::ArgF64::Fn`, `Flag::ArgBool::Fn`, `Flag::ArgBoolTrue::Fn`: read
//!   a typed scalar at the index, defaulting to `0`, the given default,
//!   `false` or `true`.
//! - `Text::ReqStr::Fn(&[Value], usize, &str) -> Result<&str, String>` and
//!   `Text::ReqString::Fn`: read a required string at the index, or `Err(msg)`.
//! - `MUST` treat a missing or mistyped value as the default; the `Arg*`
//!   helpers never fail.
//! - Refuses a missing or non-string required value with `Err(msg)` (mechanism:
//!   `Option::ok_or_else` via `Require`).
//!
//! ## Limits
//!
//! - Numeric readers accept only the exact JSON number type (`as_u64`,
//!   `as_i64`, `as_f64`); a numeric string is treated as missing.
//! - `ArgBoolTrue` returns `true` for a missing or non-boolean value.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Text;

pub mod Number;

pub mod Flag;

pub use Text::*;

pub use Number::*;

pub use Flag::*;
