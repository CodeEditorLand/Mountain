//! # LibraryMountain::IPC::ReactorDomainCommands::Descriptor::CommandDescriptor: static command metadata
//!
//! ## Contract
//!
//! - Every descriptor declares the stable `capability` id its native
//!   implementation requires and the `fallback` policy to apply when the
//!   runtime plan does not list that capability as available.
//! - `contract` is the observable routing contract (`ReadOnlyRequest`,
//!   `Request`, `Event` or `Notification`) derived from the wire and its native
//!   handler.
//! - `fallback` is `Fallback::Legacy` for every row because the existing Echo
//!   dispatcher handles every wire unchanged.
//! - `context` declares which runtime handles the row's native implementation
//!   needs: `Detached` for the runtime-free acknowledgement/read rows,
//!   `Runtime` for rows that call an existing handler taking
//!   `Arc<ApplicationRunTime>`, `ApplicationHandle` for rows that call an
//!   existing handler or inline arm taking only a Tauri `AppHandle` (output,
//!   notification, progress and `window:setTitle`), and `RuntimeAndHandle` for
//!   rows that call an existing router function which takes both.

/// Static metadata describing one runtime-dispatchable non-file IPC command.
#[derive(Clone, Copy, Debug)]
pub struct Struct {

	/// Wire method string, e.g. `environment:get`.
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

	/// Existing handler or router that owns the command.
	pub target:&'static str,

	/// Feature gate that compiles this descriptor.
	pub feature_gate:Option<&'static str>,

	/// Stable capability id required by the native implementation.
	pub capability:Capability,

	/// Policy applied when `capability` is not available in the plan.
	pub fallback:Fallback,

	/// Runtime handles the native implementation needs.
	pub context:Context::Enum,

	/// Observable routing contract of the command.
	pub contract:Reactor::Routing::Contract,
}

use Reactor::Capability::{Capability, Fallback};

use super::{ArgSpec, CancelPolicy, Context, Lane, ResultKind};
