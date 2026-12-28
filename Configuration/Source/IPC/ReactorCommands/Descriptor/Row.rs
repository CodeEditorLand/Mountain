//! # LibraryMountain::IPC::ReactorCommands::Descriptor::Row: authored source row for one file command
//!
//! ## Contract
//!
//! - `Struct` carries only the irreducible per-command policy: the
//!   `Common::IPC::Channel::Enum` variant that owns the wire string and
//!   scheduler lane, the declared argument specs, the human-readable result
//!   layout, the existing handler target and the stable capability id.
//! - `wire`, `lane`, `result`, `cancel`, `feature_gate` and `fallback` are
//!   never authored per row; `Expand::Row_Of` derives them at compile time from
//!   the canonical channel table and this table's fixed policy.
//!
//! ## Limits
//!
//! - A source row is not a dispatchable descriptor by itself; only the `Expand`
//!   projection produces `CommandDescriptor::Struct` values.
//! - The capability id stays an authored `'static` string because a dotted wire
//!   cannot be built in const code without allocation; `Expand::Valid`
//!   const-evaluates its naming policy against the channel wire.

/// One authored file command source row.
#[derive(Clone, Copy, Debug)]
pub struct Struct {

	/// Common channel variant for the command; owns the wire and lane.
	pub channel:Common::IPC::Channel::Enum,

	/// Declared arguments in decode order.
	pub args:&'static [ArgSpec::Struct],

	/// Human-readable result layout.
	pub result_layout:&'static str,

	/// Existing handler that executes the command.
	pub target:&'static str,

	/// Stable capability id required by the native implementation.
	pub capability:&'static str,
}

use super::ArgSpec;
