//! # LibraryMountain::IPC::CommandDescriptor::CommandDescriptor: static command metadata
//!
//! ## Contract
//!
//! - Every descriptor declares the stable `capability` id its native
//!   implementation requires, the `fallback` policy applied when the runtime
//!   plan does not list that capability, the runtime handles the native
//!   implementation needs (`context`) and the observable routing contract
//!   (`contract`).
//! - `feature_gate` names the Cargo slice that compiled the row
//!   (`ReactorCommands` for file rows, `ReactorDomainCommands` for non-file
//!   rows); `fallback` is `Fallback::Legacy` for every row because the existing
//!   Echo dispatcher handles every wire unchanged.

/// Static metadata describing one runtime-dispatchable IPC command.
#[derive(Clone, Copy, Debug)]
pub struct CommandDescriptor {
	/// Wire method string, e.g. `file:readFile` or `environment:get`.
	pub wire: &'static str,

	/// Common channel variant for the same wire.
	pub channel: Common::IPC::Channel::Enum,

	/// Declared arguments in decode order.
	pub args: &'static [ArgSpec::ArgumentSpec],

	/// Result encoding.
	pub result: ResultKind::ReactorDescriptorResultKind,

	/// Human-readable result layout.
	pub result_layout: &'static str,

	/// Scheduling lane, derived from `channel.Priority()`.
	pub lane: Lane::ReactorDescriptorLaneEnum,

	/// Cancellation policy for this command.
	pub cancel: CancelPolicy::ReactorDescriptorCancelPolicy,

	/// Existing handler or router that owns the command.
	pub target: &'static str,

	/// Feature gate that compiles this descriptor slice.
	pub feature_gate: Option<&'static str>,

	/// Stable capability id required by the native implementation.
	pub capability: Capability,

	/// Policy applied when `capability` is not available in the plan.
	pub fallback: Fallback,

	/// Runtime handles the native implementation needs.
	pub context: Context::CommandDescriptorContext,

	/// Observable routing contract of the command.
	pub contract: Reactor::Routing::Contract::Contract,
}

use Reactor::Capability::Capability::Capability;
use Reactor::Capability::Fallback::Fallback;

use super::{ArgSpec, CancelPolicy, Context, Lane, ResultKind};