//! # ReactorDescriptor::Lane: scheduling lane for a command
//!
//! ## Contract
//!
//! - `ReactorDescriptorLaneEnum` names `High`, `Normal` and `Low`, mirroring
//!   `Common::IPC::Channel::Priority::ChannelPriorityEnum`.
//! - `From<Common::IPC::Channel::Priority::ChannelPriorityEnum>` maps each
//!   channel priority lane one-to-one so a descriptor's lane agrees with
//!   `Channel::Priority()`.
//!
//! ## Limits
//!
//! - Carries no numeric ordering; ordering belongs to the Echo scheduler.

/// The scheduling lanes a command descriptor can declare.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactorDescriptorLaneEnum {
	/// Direct user action.
	High,

	/// Everything not classified as `High` or `Low`.
	Normal,

	/// Background or deferrable work.
	Low,
}

pub mod FromPriority;
