//! # LibraryMountain::IPC::ReactorCommands::Descriptor::CommandDescriptor: static command metadata
//!
//! ## Contract
//!
//! - Every descriptor declares the stable `capability` id its native
//!   implementation requires and the `fallback` policy to apply when the
//!   runtime plan does not list that capability as available.
//! - `fallback` is `Fallback::Legacy` for every row in this slice because the
//!   existing Echo dispatcher handles all twelve wires unchanged.

/// Static metadata describing one runtime-dispatchable IPC command.
#[derive(Clone, Copy, Debug)]
pub struct Struct {

	/// Wire method string, e.g. `file:readFile`.
	pub wire:&'static str,

	/// Common channel variant for the same wire.
	pub channel:Common::IPC::Channel::Enum,

	/// Declared arguments in decode order.
	pub args:&'static [ArgSpec::Struct],

	/// Result encoding.
	pub result:ResultKind::Enum,

	/// Human-readable result layout.
	pub result_layout:&'static str,

	/// Scheduling lane, derived from `channel.Priority()`.
	pub lane:Lane::Enum,

	/// Cancellation policy for this command.
	pub cancel:CancelPolicy::Enum,

	/// Existing handler that executes the command.
	pub target:&'static str,

	/// Feature gate that compiles this descriptor.
	pub feature_gate:Option<&'static str>,

	/// Stable capability id required by the native implementation.
	pub capability:Capability,

	/// Policy applied when `capability` is not available in the plan.
	pub fallback:Fallback,
}

use Reactor::Capability::{Capability, Fallback};

use super::{ArgSpec, CancelPolicy, Lane, ResultKind};
