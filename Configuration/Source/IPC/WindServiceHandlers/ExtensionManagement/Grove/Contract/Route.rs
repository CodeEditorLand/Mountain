//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route: command dispatch
//!
//! ## Contract
//!
//! - `Fn(Command, Arguments) -> Option<Result<Value, String>>`: dispatches one
//!   `grove:*` command, or `None` for an unknown command.
//!
//! ## Limits
//!
//! - Only the six Grove Spine commands are recognised.

/// Dispatches one `grove:*` command, or `None` for an unknown command.
pub fn Fn(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"grove:registerService" => Some(Register::Fn(Arguments)),

		"grove:updateService" => Some(Update::Fn(Arguments)),

		"grove:heartbeat" => Some(Heartbeat::Fn(Arguments)),

		"grove:unregisterService" => Some(Unregister::Fn(Arguments)),

		"grove:getServiceInfo" => Some(GetServiceInfo::Fn(Arguments)),

		"grove:getAllServices" => Some(GetAllServices::Fn()),

		_ => None,
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::GetAllServices;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::GetServiceInfo;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Heartbeat;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Register;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Unregister;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Update;
