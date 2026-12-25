//! # CreateEffectForRequest::NativeHost: the native-host method
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true only for `NativeHost.OpenExternal`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that opens the URI with the platform handler.
//! - `MUST NOT` open `javascript:`, `data:`, `vbscript:` or `file:` URIs and
//!   MUST reject an empty URI (mechanism: prefix `match` and early `return
//!   Err`).
//! - `MUST` run the open call inside `spawn_blocking` and return `true` on
//!   success.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate other URI schemes or the target handler; it delegates to
//!   the OS opener.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Native-host method predicate.
#[path = "NativeHost/Matches.rs"]
pub mod Matches;

/// Native-host effect constructor.
#[path = "NativeHost/CreateEffect.rs"]
pub mod CreateEffect;
