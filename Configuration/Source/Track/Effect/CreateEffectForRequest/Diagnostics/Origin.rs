//! # CreateEffectForRequest::Diagnostics::Origin: diagnostics ext-host origin stamping
//!
//! ## Contract
//!
//! - `ExtHostOrigin::Const`: the `extHost0` origin id stamped on markers
//!   reported through the MainThread `changeMany` path.
//! - `StampExtHostOrigin::Fn(&Value) -> Value`: stamps `origin: "extHost0"` on
//!   every marker in `Entries` that has no origin.
//!
//! ## Limits
//!
//! - The origin id is fixed to the single shared Land extension host; the
//!   helpers do not filter by owner.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Ext-host marker origin id.
#[path = "Origin/ExtHostOrigin.rs"]
pub mod ExtHostOrigin;

/// Ext-host origin stamper.
#[path = "Origin/StampExtHostOrigin.rs"]
pub mod StampExtHostOrigin;
