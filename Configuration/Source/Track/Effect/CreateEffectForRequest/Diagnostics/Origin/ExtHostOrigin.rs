//! # CreateEffectForRequest::Diagnostics::Origin::ExtHostOrigin: ext-host marker origin id
//!
//! ## Contract
//!
//! - `Const`: the `extHost0` origin id stamped on markers reported through the
//!   MainThread `changeMany` path.
//!
//! ## Limits
//!
//! - Fixed to the single shared Land extension host (`extHost0`).

/// Ext-host id stamped on markers reported through the MainThread
/// `changeMany` path. Land hosts one shared extension host (`extHost0`), so
/// the origin filter matches vanilla `MainThreadDiagnostics`'s
/// `extHost<N>` filter.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) const Const:&str =
	"extHost0";
