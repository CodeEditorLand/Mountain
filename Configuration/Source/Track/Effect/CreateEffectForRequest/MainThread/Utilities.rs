//! # CreateEffectForRequest::MainThread::Utilities: shared MainThread family helpers
//!
//! ## Contract
//!
//! - `KeyText::Fn(&Value) -> String`: reads a handle-ish value (string, number,
//!   boolean or `{ external/value/path/fsPath/id/handle/sessionResource/
//!   resource }`) into its string form; the union of the fallbacks the chat,
//!   language-model, notebook, testing and service families used to carry
//!   separately.
//! - `KeyAt::Fn(&Value, usize) -> String`: reads the positional argument at
//!   `Index` as text through `KeyText::Fn`.
//! - `ValueAt::Fn(&Value, usize) -> Value`: reads the positional argument at
//!   `Index` as an owned value (`null` when absent).
//! - `NowMillis::Fn() -> u64`: current wall-clock time in milliseconds since
//!   the Unix epoch.
//! - `HandleValue::Fn(&str) -> Value`: converts a stored provider handle key
//!   into the numeric handle the vanilla ext-host maps expect, keeping the raw
//!   text for non-numeric keys.
//! - `ReverseRequest::Fn(&Arc<ApplicationRunTime>, &str, Value, u64) ->
//!   Result<Value, String>`: sends one `cocoon-main` reverse request with a raw
//!   ext-host method name and formats a transport failure as `<Method>:
//!   <error>`.
//!
//! ## Limits
//!
//! - The helpers are pure formatting/transport shims; they hold no state and
//!   never log or persist values.
//! - `KeyText::Fn` is intentionally a superset of the former per-family
//!   readers: a value carrying only `fsPath`, `sessionResource` or `resource`
//!   now yields that fallback instead of an empty string.
//! - `ReverseRequest::Fn` is the non-cancellable form used by the
//!   language-model and notebook families; the cancellable variant stays with
//!   the language-model settings-search flow.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Handle-ish value reader.
pub mod KeyText;

/// Positional text reader.
pub mod KeyAt;

/// Positional value reader.
pub mod ValueAt;

/// Wall-clock milliseconds.
pub mod NowMillis;

/// Stored handle to numeric value conversion.
pub mod HandleValue;

/// Non-cancellable reverse request.
pub mod ReverseRequest;
