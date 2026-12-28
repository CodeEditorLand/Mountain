//! # CreateEffectForRequest::Diagnostics::Origin: diagnostics ext-host origin id
//!
//! ## Contract
//!
//! - `ExtHostOrigin::Const`: the `extHost0` origin id filtered out of the
//!   Cocoon mirror fan-out so ext-host markers are not echoed back.
//! - `StampExtHostOrigin::Fn`: stamps the ext-host origin on markers that
//!   carry none, used by the ext-host `changeMany` wire.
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

/// Ext-host marker origin stamper.
#[path = "Origin/StampExtHostOrigin.rs"]
pub mod StampExtHostOrigin;
