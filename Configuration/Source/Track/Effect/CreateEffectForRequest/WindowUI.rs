//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI: window methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `Window.` prefix.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `Window.ShowMessage`, `Window.ShowQuickPick`,
//!   `Window.ShowInputBox`, `Window.ShowOpenDialog` and
//!   `Window.ShowSaveDialog`; returns `None` otherwise.
//! - `Window.ShowMessage` with no items emits `sky://notification/show` and
//!   returns `null`; with items it registers a pending request, emits
//!   `sky://ui/show-message-request` and awaits the reply, returning its value
//!   or `null`.
//! - The dialog methods register a pending request, emit the matching `sky://`
//!   channel with `{ nonce, args }` and await the reply; a dropped sender
//!   resolves to `null`.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an emit failure by removing the pending request and returning
//!   `Err(String)` for dialogs or `null` for `Window.ShowMessage` (mechanism:
//!   `match` on the emit `Result`).
//!
//! ## Limits
//!
//! - Does not cover every `Window.*` method; an unlisted method fails in the
//!   dispatcher.
//! - Does not time out the wait for the frontend reply.
//! - Does not report `Window.ShowMessage` emit failures to the caller.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a window method.
pub fn Matches(MethodName:&str) -> bool {
	// Matches every Window.* method; only the arms in CreateEffect handle it.
	crate::EffectClaims::Matches("WindowUI", MethodName)
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{ArrayUnwrap, EnsureArray},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a window method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the frontend reply or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Window.ShowMessage" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				use tauri::Emitter;

				let AppHandle = run_time.Environment.ApplicationHandle.clone();

				let Payload = ArrayUnwrap(&Parameters);

				let Message =
					M!(Payload |> Key("message") |> Texted |> Or("") |> Genic);

				let Level = M!(Payload |> Key("level") |> Texted |> Or("info") |> Genic);

				let Items = M!(Payload
					|> Key("items")
					|> Listed
					|> Map(|A| A.clone())
					|> Default);

				let Options = M!(Payload
					|> Key("options")
					|> Clone
					|> Or(json!({})));

				if Items.is_empty() {
					// Fire-and-forget: no action buttons needed.
					let _ = AppHandle.emit(
						"sky://notification/show",
						json!({
							"message": Message,
							"severity": Level,
							"actions": [],
							"options": Options,
						}),
					);

					return Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:WindowUI",
					));
				}

				// Round-trip: emit to the show-message-request channel
				// (which INotificationService handles with real action
				// buttons) and block until the user clicks or dismisses.
				static UIMessageSequence:AtomicU64 = AtomicU64::new(1);

				let Nonce = format!(
					"msg-{}",
					UIMessageSequence.fetch_add(1, AO::Relaxed)
				);

				let (tx, rx) = tokio::sync::oneshot::channel();

				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				let Actions:Vec<serde_json::Value> = Items
					.iter()
					.map(|Item| {
						if Item.is_string() {
							json!({ "title": Item })
						} else {
							Item.clone()
						}
					})
					.collect();

				match AppHandle.emit(
					"sky://ui/show-message-request",
					json!({
						"RequestIdentifier": Nonce,
						"Payload": {
							"Severity": Level,
							"Message": Message,
							"Options": { "Actions": Actions },
						},
					}),
				) {
					Err(Error) => {
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce);

						dev_log!(
							"notification",
							"warn: [Window.ShowMessage] emit failed: {}",
							Error
						);

						return Store::Discard::Ack(
							Store::Discard::Reason::New("Effect:WindowUI"),
						);
					},

					Ok(_) => {},
				}

				match rx.await {
					Ok(Ok(Value)) => Ok(Value),
					_ => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:WindowUI",
						))
					},
				}
			})
		},

		"Window.ShowQuickPick"
		| "Window.ShowInputBox"
		| "Window.ShowOpenDialog"
		| "Window.ShowSaveDialog" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				use tauri::Emitter;

				let Args = EnsureArray(&Parameters);

				let Channel = match MethodNameOwned.as_str() {
					"Window.ShowQuickPick" => "sky://quickpick/show",
					"Window.ShowInputBox" => "sky://input-box/show",
					"Window.ShowOpenDialog" => "sky://dialog/open",
					"Window.ShowSaveDialog" => "sky://dialog/save",
					_ => "sky://quickpick/show",
				};

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				static UISequence:AtomicU64 = AtomicU64::new(1);

				let Nonce =
					format!("ui-{}", UISequence.fetch_add(1, AO::Relaxed));

				// Register the reply channel before emitting so the
				// frontend can never race-resolve before we are waiting.
				let (tx, rx) = tokio::sync::oneshot::channel();

				run_time
					.Environment
					.ApplicationState
					.UI
					.AddPendingRequest(Nonce.clone(), tx);

				let AppHandle = run_time.Environment.ApplicationHandle.clone();

				match AppHandle
					.emit(Channel, json!({ "nonce": Nonce, "args": Args }))
				{
					Err(Error) => {
						// Emit failed -- remove the dangling sender so the map
						// does not grow unboundedly on repeated failures.
						run_time
							.Environment
							.ApplicationState
							.UI
							.RemovePendingRequest(&Nonce.clone());

						dev_log!(
							"ipc",
							"warn: [{}] {} emit failed: {}",
							MethodNameOwned,
							Channel,
							Error
						);

						return Err(format!(
							"[{}] emit failed: {}",
							MethodNameOwned, Error
						));
					},

					Ok(_) => {},
				}

				// Block until the frontend calls ResolveUIRequest with
				// the same nonce, or the sender is dropped (dialog
				// dismissed / window closed).
				match rx.await {
					Ok(Ok(Value)) => Ok(Value),
					Ok(Err(Failure)) => Err(Failure.to_string()),
					Err(_RecvError) => {
						// Sender was dropped without a reply -- the user
						// dismissed the dialog.  Return null so the extension
						// host sees `undefined` (VS Code contract for cancelled
						// quick-pick / input-box).
						dev_log!(
							"ipc",
							"[{}] dialog dismissed (nonce dropped)",
							MethodNameOwned
						);

						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:WindowUI",
						))
					},
				}
			})
		},

		_ => None,
	}
}
