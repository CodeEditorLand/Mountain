//! # Mountain::IPC::WindServiceHandlers::Extension::NotifyCocoonDeltaExtensions: post-install Cocoon notification
//!
//! ## Contract
//!
//! - `Fn(ToAdd, ToRemove)`: spawns a fire-and-forget task that sends
//!   `$deltaExtensions` with `{toAdd, toRemove}` and, when that succeeds,
//!   `$activateByEvent` for `onStartupFinished`, each with a 10 s timeout.
//! - `MUST` return immediately without awaiting the RPCs.
//! - Refuses missing Cocoon or RPC failures by logging and swallowing them; the
//!   activation burst is skipped when `$deltaExtensions` fails (mechanism:
//!   `match` on `Result`).
//!
//! ## Limits
//!
//! - Does not retry or report failures to the caller.
//! - Fires only `onStartupFinished`, not `*`.

use serde_json::{Value, json};

use crate::{Vine, dev_log};

/// Cocoon sidecar identifier; matches
/// `CocoonManagement::CocoonSideCarIdentifier`.
const CocoonSideCarIdentifier:&str = "cocoon-main";

/// Timeout for fire-and-forget `$deltaExtensions` notifications; long
/// enough to survive a busy Cocoon but short enough that install
/// feedback isn't blocked on a stalled extension host.
const CocoonDeltaTimeoutMilliseconds:u64 = 10_000;

/// Notifies Cocoon of added/removed extensions and activates
/// `onStartupFinished` without blocking the caller.
pub fn Fn(ToAdd:Vec<Value>, ToRemove:Vec<Value>) {
	tokio::spawn(async move {
		let Parameters = json!({
			"toAdd": ToAdd,
			"toRemove": ToRemove,
		});

		match crate::Vine::Client::SendRequest::Fn(
			&CocoonSideCarIdentifier.to_string(),
			"$deltaExtensions".to_string(),
			Parameters,
			CocoonDeltaTimeoutMilliseconds,
		)
		.await
		{
			Ok(Response) => {
				dev_log!(
					"extensions",
					"$deltaExtensions applied: {}",
					Response
				);
			},
			Err(Error) => {
				dev_log!(
					"extensions",
					"warn: $deltaExtensions failed (non-fatal): {}",
					Error
				);

				// Skip the activation burst when delta itself failed.
				return;
			},
		}

		// Only `onStartupFinished` is fired post-delta - the one event
		// guaranteed to be already satisfied by the time user
		// interaction could reach the install handler (lifecycle phase
		// Ready). Firing `"*"` would over-activate lazy extensions.
		for Event in ["onStartupFinished"] {
			let ActivationParameters = json!({ "activationEvent": Event });

			match crate::Vine::Client::SendRequest::Fn(
				&CocoonSideCarIdentifier.to_string(),
				"$activateByEvent".to_string(),
				ActivationParameters,
				CocoonDeltaTimeoutMilliseconds,
			)
			.await
			{
				Ok(Response) => {
					dev_log!(
						"extensions",
						"$activateByEvent({}) post-delta applied: {}",
						Event,
						Response
					);
				},
				Err(Error) => {
					dev_log!(
						"extensions",
						"warn: $activateByEvent({}) post-delta failed \
						 (non-fatal): {}",
						Event,
						Error
					);
				},
			}
		}
	});
}
