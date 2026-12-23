//! # LibraryMountain::IPC::WindServiceHandlers::Extension::NotifyCocoonDeltaExtensions: post-install Cocoon notification
//!
//! ## Contract
//!
//! - `Fn(ToAdd, ToRemove, LanguageIds)`: spawns a fire-and-forget task that
//!   sends `$deltaExtensions` with `{toAdd, toRemove}` and, when that
//!   succeeds, `$acceptLanguageIds` with the refreshed `{ ids }` registry and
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

/// Timeout for fire-and-forget `$deltaExtensions` notifications; long
/// enough to survive a busy Cocoon but short enough that install
/// feedback isn't blocked on a stalled extension host.
const CocoonDeltaTimeoutMilliseconds:u64 = 10_000;

/// Notifies Cocoon of added/removed extensions, pushes the refreshed language
/// registry and activates `onStartupFinished` without blocking the caller.
pub fn Fn(ToAdd:Vec<Value>, ToRemove:Vec<Value>, LanguageIds:Vec<String>) {
	tokio::spawn(async move {
		match crate::Vine::Client::SendRequest::Fn(
			&crate::Relay::TARGET.to_string(),
			"$deltaExtensions".to_string(),
			json!({
				"toAdd": ToAdd,
				"toRemove": ToRemove,
			}),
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

		// Push the refreshed language registry before activating: an extension
		// that calls `vscode.languages.getLanguages()` during activation must
		// see the installed/removed languages.
		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			crate::Relay::TARGET.to_string(),
			"$acceptLanguageIds".to_string(),
			json!({ "ids": LanguageIds }),
		)
		.await
		{
			dev_log!(
				"languages",
				"warn: $acceptLanguageIds failed (non-fatal): {}",
				Error
			);
		}

		// Only `onStartupFinished` is fired post-delta - the one event
		// guaranteed to be already satisfied by the time user
		// interaction could reach the install handler (lifecycle phase
		// Ready). Firing `"*"` would over-activate lazy extensions.
		for Event in ["onStartupFinished"] {
			match crate::Vine::Client::SendRequest::Fn(
				&crate::Relay::TARGET.to_string(),
				"$activateByEvent".to_string(),
				json!({ "activationEvent": Event }),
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
