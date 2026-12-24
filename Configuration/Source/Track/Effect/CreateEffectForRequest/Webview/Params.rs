//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params: webview parameter readers
//!
//! ## Contract
//!
//! - `Field::Fn(&Value, &str, usize) -> Value`: returns a clone of the named
//!   object field, or the positional value at the index, `Null` when neither is
//!   present.
//! - `At::Fn(&Value, usize) -> Value`: returns a clone of the positional value
//!   at the index, or `Null`.
//! - `TextAt::Fn(&Value, &str, usize) -> String`: reads the string at a named
//!   field or positional index, or `""`.
//! - `ProviderHandleOf::Fn(&Value) -> u32`: reads a provider handle from a
//!   named `providerHandle`/`handle`/`provider_handle` field or a scalar first
//!   positional argument; `0` asks the provider to mint one.
//! - `OptionsOf::Fn(&Value, usize) -> Value`: reads a named `options` field or
//!   positional index (unwrapping a named `args` array).
//! - `SidecarOf::Fn(&Value) -> String`: reads a named `sidecar` field,
//!   defaulting to `"cocoon-main"`.
//! - `WebviewBuffersOf::Fn(&Value) -> Value`: reads named `buffers`/`transfer`/
//!   `arrayBuffers` or positional arguments after the handle and message;
//!   returns `[]` when none are present.
//! - `WebviewViewIDOf::Fn(&Value, bool) -> String`: reads a view id from a
//!   named field, a positional array or a named `args` array; an empty second
//!   element falls through only when the bool is true.
//!
//! ## Limits
//!
//! - Does not validate or coerce values beyond the documented fallbacks.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Named-or-positional field reader.
#[path = "Params/Field.rs"]
pub mod Field;

/// Positional value reader.
#[path = "Params/At.rs"]
pub mod At;

/// Named-or-positional text reader.
#[path = "Params/TextAt.rs"]
pub mod TextAt;

/// Provider handle reader.
#[path = "Params/ProviderHandleOf.rs"]
pub mod ProviderHandleOf;

/// Registration options reader.
#[path = "Params/OptionsOf.rs"]
pub mod OptionsOf;

/// Sidecar name reader.
#[path = "Params/SidecarOf.rs"]
pub mod SidecarOf;

/// Transfer-buffer reader.
#[path = "Params/WebviewBuffersOf.rs"]
pub mod WebviewBuffersOf;

/// Webview view id reader.
#[path = "Params/WebviewViewIDOf.rs"]
pub mod WebviewViewIDOf;
