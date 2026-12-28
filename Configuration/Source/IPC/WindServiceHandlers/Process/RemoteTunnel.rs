//! # LibraryMountain::IPC::WindServiceHandlers::Process::RemoteTunnel: remote tunnel channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `remoteTunnel:*` with the disconnected state:
//!   - `getTunnelStatus`, `initialize`, `startTunnel` → `{ type: "disconnected"
//!     }`;
//!   - `getMode` → `{ active: false }`;
//!   - `stopTunnel` acks `RemoteTunnel:Stopped`;
//!   - `getTunnelName`, `getAccount`, `getSessionToken` ack
//!     `RemoteTunnel:GetTunnelName`, `RemoteTunnel:GetAccount`,
//!     `RemoteTunnel:GetSessionToken` (each yielding `null`);
//!   - unknown `remoteTunnel:*` commands return `None`.
//! - `MUST` report the disconnected state rather than inventing a tunnel or
//!   account.
//!
//! ## Limits
//!
//! - Does not connect to any tunnel service or hold credentials.
//! - Arguments are ignored.
//! - The disconnected state is the honest unavailable state, not a placeholder
//!   for a proprietary service: Land ships no tunnel service, no
//!   `code-tunnel`/`code-tunnel-insiders` CLI binary and no GitHub credentials,
//!   so no remote tunnel can be started from this channel. `tunnel-forwarding`
//!   is staged as a built-in extension, but it only provides the extension-side
//!   tunnel provider (via the proposed `tunnelFactory` API and a GitHub
//!   session); the local port-forwarding bridge that consumes an extension
//!   provider is `Sky/Source/Function/Sky/Bridge/InstallTunnelForwarding.ts`
//!   together with `MainThreadServices`' `setTunnelProvider` event
//!   (`sky://tunnel/provider-changed`) and Cocoon's `tunnel.forwardPort` route.
//!   None of those paths invent a remote tunnel.

/// Dispatches one `remoteTunnel:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"remoteTunnel:getTunnelStatus"
		| "remoteTunnel:initialize"
		| "remoteTunnel:startTunnel" => Some(Ok(json!({ "type": "disconnected" }))),

		"remoteTunnel:getMode" => Some(Ok(json!({ "active": false }))),

		"remoteTunnel:stopTunnel" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"RemoteTunnel:Stopped",
				),
			))
		},

		"remoteTunnel:getTunnelName" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"RemoteTunnel:GetTunnelName",
				),
			))
		},

		"remoteTunnel:getAccount" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"RemoteTunnel:GetAccount",
				),
			))
		},

		"remoteTunnel:getSessionToken" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"RemoteTunnel:GetSessionToken",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn RemoteTunnel_Reports_Disconnected() {
		assert_eq!(
			Route("remoteTunnel:getTunnelStatus", &[])
				.expect("status arm")
				.unwrap(),

			json!({ "type": "disconnected" })
		);

		assert_eq!(
			Route("remoteTunnel:getMode", &[]).expect("mode arm").unwrap(),

			json!({ "active": false })
		);

		assert!(
			Route("remoteTunnel:stopTunnel", &[]).expect("stop arm").is_ok()
		);

		assert_eq!(
			Route("remoteTunnel:getTunnelName", &[])
				.expect("tunnel name arm")
				.unwrap(),

			Value::Null
		);

		assert_eq!(
			Route("remoteTunnel:getAccount", &[])
				.expect("account arm")
				.unwrap(),

			Value::Null
		);

		assert_eq!(
			Route("remoteTunnel:getSessionToken", &[])
				.expect("session token arm")
				.unwrap(),

			Value::Null
		);

		assert!(Route("remoteTunnel:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
