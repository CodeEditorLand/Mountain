//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Kind: policy value kind
//!
//! ## Contract
//!
//! - `PolicyKindEnum`: the type a watched policy definition expects, mirroring the
//!   upstream `{ type: 'string' | 'number' | 'boolean' }` declaration:
//!   `String`, `Number` or `Boolean`.
//!
//! ## Limits
//!
//! - Plain data.

/// The type a watched policy definition expects, mirroring the upstream
/// `{ type: 'string' | 'number' | 'boolean' }` declaration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PolicyKindEnum {

	/// A string-valued policy setting.
	String,

	/// A numeric policy setting.
	Number,

	/// A boolean policy setting.
	Boolean,
}
