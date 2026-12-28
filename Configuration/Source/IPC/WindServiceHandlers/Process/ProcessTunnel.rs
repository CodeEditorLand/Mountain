//! # LibraryMountain::IPC::WindServiceHandlers::Process::ProcessTunnel: process tunnel methods
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   tunnel methods that ride the `process` channel:
//!   - `process:createTunnel()` → `{ id: "" }` (no tunnel is allocated);
//!   - `process:startTunnel()` → `{}`;
//!   - `process:setAddress`, `process:setTunnelInUse`, `process:destroyTunnel`
//!     ack `ProcessTunnel:<Method>`;
//!   - any other `process:*` command returns `None` so the process
//!     introspection arms keep handling them.
//! - `MUST` return `None` for non-tunnel `process:*` commands.
//!
//! ## Limits
//!
//! - Does not open or manage a network tunnel; the tunnel id is always empty.
//! - Arguments are ignored.
//! - These legacy `process:*` tunnel methods are acknowledgement-only by
//!   design. Local port forwarding through an extension tunnel provider does
//!   not use them: the ext host calls the MainThread
//!   `$setTunnelProvider`/`$forwardPort` protocol, which Mountain records in
//!   `MainThread.Services.TunnelProvider` and forwards to Cocoon
//!   (`tunnel.forwardPort` -> `ExtHostTunnelService.$forwardPort`), while Sky's
//!   `InstallTunnelForwarding` bridge mirrors the provider state onto the
//!   workbench `ITunnelService`. No network tunnel or SSH connection is opened
//!   here.

/// Dispatches one `process` tunnel command, or `None` when not a tunnel method.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"process:createTunnel" => Some(Ok(json!({ "id": "" }))),

		"process:startTunnel" => Some(Ok(json!({}))),

		"process:setAddress" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"ProcessTunnel:SetAddress",
				),
			))
		},

		"process:setTunnelInUse" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"ProcessTunnel:SetTunnelInUse",
				),
			))
		},

		"process:destroyTunnel" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"ProcessTunnel:DestroyTunnel",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn ProcessTunnel_Acks_Tunnel_Methods() {
		assert_eq!(
			Route("process:createTunnel", &[]).expect("create arm").unwrap(),

			json!({ "id": "" })
		);

		assert_eq!(
			Route("process:startTunnel", &[]).expect("start arm").unwrap(),

			json!({})
		);

		assert!(
			Route("process:destroyTunnel", &[]).expect("destroy arm").is_ok()
		);

		assert!(Route("process:getPid", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
