//! # CreateEffectForRequest::Diagnostics::Mirror: diagnostics Cocoon mirror fan-out
//!
//! ## Contract
//!
//! - `MirrorPairsFor::Fn(&[String], &BBTreeMap<String, BBTreeMap<String,
//!   Vec<MarkerDataDTO>>>) -> Vec<Value>`: builds `[[uriComponents, markers],
//!   ...]` for `URIs` from every owner's post-update state, omitting markers
//!   whose origin is the reporting ext host.
//! - `NotifyDiagnosticsChanged::Fn(&str, Vec<String>, Vec<Value>)`: sends the
//!   legacy `$acceptDiagnosticsChanged` mirror notification to Cocoon; the
//!   result is best-effort and ignored.
//!
//! ## Limits
//!
//! - Does not await or report the Cocoon notification; callers ignore its
//!   result.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Mirror pair builder.
#[path = "Mirror/MirrorPairsFor.rs"]
pub mod MirrorPairsFor;

/// Cocoon mirror notification sender.
#[path = "Mirror/NotifyDiagnosticsChanged.rs"]
pub mod NotifyDiagnosticsChanged;
