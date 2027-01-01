//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::Fn::Fn: post-install Cocoon notification

/// Notifies Cocoon of added/removed extensions, pushes the refreshed language
/// registry and activates `onStartupFinished` without blocking the caller.
pub fn Fn(ToAdd: Vec<Value>, ToRemove: Vec<Value>, LanguageIDs: Vec<String>) {
	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendRequest::Fn(
				&crate::Relay::Target::Const.to_string(),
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

			// Push the refreshed language registry before activating: an
			// extension that calls `vscode.languages.getLanguages()` during
			// activation must see the installed/removed languages.
			M!(Vine::Client::Dispatch::SendNotification::Fn(
				crate::Relay::Target::Const.to_string(),

				"$acceptLanguageIds".to_string(),

				json!({ "ids": LanguageIDs }),
			)
			.await |> Best_Effort(|Error| dev_log!(
					"languages",

					"warn: $acceptLanguageIds failed (non-fatal): {}",

					Error
				)));

			// Only `onStartupFinished` is fired post-delta - the one event
			// guaranteed to be already satisfied by the time user
			// interaction could reach the install handler (lifecycle phase
			// Ready). Firing `"*"` would over-activate lazy extensions.
			for Event in ["onStartupFinished"] {
				match Vine::Client::Dispatch::SendRequest::Fn(
					&crate::Relay::Target::Const.to_string(),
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

use serde_json::{Value, json};

use super::CocoonDeltaTimeoutMilliseconds::Const as CocoonDeltaTimeoutMilliseconds;
use crate::dev_log;
