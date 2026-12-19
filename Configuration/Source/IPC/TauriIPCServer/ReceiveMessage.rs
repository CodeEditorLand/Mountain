//! # Mountain::IPC::TauriIPCServer::ReceiveMessage: envelope entry point for
//! Wind IPC messages
//!
//! ## Contract
//!
//! - `Fn(app_handle:tauri::AppHandle, Message:TauriIPCMessage) -> Result<(),
//!   String>`: handles a `Cancel` envelope (`Kind: "Cancel"` or `Type:
//!   "cancel"`) by keying the request's correlation id under `(channel,
//!   correlation id)`, consuming the in-flight handler through
//!   `IPC::Cancellation::Consume` and emitting a `Cancelled: true` completion;
//!   every other envelope is permission-checked and dispatched through
//!   `TauriIPCServer::IncomingMessage`.
//! - `MUST` reuse the request's own correlation id (`CorrelationId`,
//!   `correlationId` or `correlation_id`) instead of minting a parallel one
//!   (mechanism: `CorrelationIDOf`).
//! - `MUST NOT` emit a second completion for a duplicate cancel or any
//!   completion for a cancel whose key was already settled (mechanism:
//!   `cancel_registry` and `settled_registry` set lookups).
//! - `MUST` keep each tombstone registry at or below `RegistryLimit` entries by
//!   clearing it with a warning on overflow (mechanism: `BoundRegistry`).
//! - `MUST` drop a stale cancel tombstone and record a settled tombstone for a
//!   correlated envelope that was dispatched (mechanism: `Guard.remove` and
//!   `Guard.insert`).
//! - Refuses a missing `TauriIPCServer` in app state with `"IPC Server not
//!   found in application state"`, and a denied permission with `"Permission
//!   denied: <cause>"` after logging a `PermissionDenied` event (mechanism:
//!   `match` on `try_state` and `Result`).
//!
//! ## Limits
//!
//! - Degrades to `Ok(())` instead of an error for a poisoned cancel or settled
//!   registry, a cancel without a correlation id and a cancel on a blank
//!   channel.
//! - A registry cleared at `RegistryLimit` forgets earlier tombstones, so
//!   duplicate and late cancels are not suppressed until new ones are stored.
//! - A failed cancel-completion emit is logged, not returned.
//!
//! Implementation detail: `RegistryLimit`, `RegistryKey`, `BoundRegistry`,
//! `IsCancelMessage` and `CorrelationIDOf` are private helpers used only by
//! `Fn`.

use std::collections::HashSet;

use tauri::Manager;

use super::{
	SecurityEvent,
	SecurityEventType,
	TauriIPCMessage,
	TauriIPCServer,
};
use crate::dev_log;

/// Hard ceiling on the per-server cancel/settle tombstones. The two removal
/// sites (settle and cancel-consumption) keep the working set small; this cap
/// guarantees the sets never grow without bound even when ids are never
/// reused. On overflow the registry is cleared with a warning, so duplicate
/// detection degrades instead of the IPC server.
const RegistryLimit:usize = 4096;

/// Scope key for the cancel/settle registry. The message channel is the
/// per-session discriminator present on every envelope; pairing it with the
/// caller-supplied correlation id means two sessions that reuse the same id
/// can no longer see each other's tombstones. A blank channel cannot be
/// scoped: warn and return `None` so the caller degrades rather than poisoning
/// a shared entry.
fn RegistryKey(Channel:&str, ID:&str) -> Option<(String, String)> {
	if Channel.trim().is_empty() {
		dev_log!(
			"ipc",
			"warn: [TauriIPCServer] registry key has no channel - degrading \
			 without session scope"
		);

		return None;
	}

	Some((Channel.to_string(), ID.to_string()))
}

/// Warn and clear a registry that reached `RegistryLimit` so it stays bounded.
/// Late/duplicate-cancel detection degrades for a single window; the IPC
/// server itself never panics.
fn BoundRegistry(Name:&str, Guard:&mut HashSet<(String, String)>) {
	if Guard.len() >= RegistryLimit {
		dev_log!(
			"ipc",
			"warn: [TauriIPCServer] {} registry reached {} entries - clearing \
			 to stay bounded",
			Name,
			RegistryLimit
		);

		Guard.clear();
	}
}

/// True when the incoming envelope carries the `Cancel` variant, either as
/// the typed command `Kind` or as the Cocoon `Type: "cancel"` request type.
fn IsCancelMessage(Message:&TauriIPCMessage) -> bool {
	let Kind = M!(Message.data |> Key("Kind") |> Texted);

	match Kind {
		Some("Cancel") => true,

		_ => {
			matches!(M!(Message.data |> Key("Type") |> Texted), Some("cancel"))
		},
	}
}

/// Reuse the request's existing correlation id; never mint a parallel one.
fn CorrelationIDOf(Message:&TauriIPCMessage) -> Option<String> {
	["CorrelationId", "correlationId", "correlation_id"].into_iter().find_map(
		|Key| M!(Message.data |> Key(Key) |> Texted |> Map(str::to_string)),
	)
}

/// Handles one envelope from Wind: a cancel envelope is answered here, any
/// other envelope is permission-checked and dispatched.
///
/// # Errors
/// Returns `"IPC Server not found in application state"` when the server is
/// absent, `"Permission denied: <cause>"` when permission validation fails, or
/// the result of `TauriIPCServer::IncomingMessage`.
pub(crate) async fn Fn(
	app_handle:tauri::AppHandle,

	Message:TauriIPCMessage,
) -> Result<(), String> {
	dev_log!(
		"ipc",
		"[TauriIPCServer] Received IPC Message from Wind on channel: {}",
		Message.channel
	);

	// Get the IPC server instance from application state
	match app_handle.try_state::<TauriIPCServer>() {
		Some(ipc_server) => {
			// Envelope-level cancellation. A `Cancel` variant is keyed by the
			// request's existing CorrelationID and is acknowledged with a
			// cancelled completion instead of being dispatched to a handler.
			if IsCancelMessage(&Message) {
				let ID = match CorrelationIDOf(&Message) {
					Some(ID) if !ID.trim().is_empty() => ID,

					_ => {
						dev_log!(
							"ipc",
							"warn: [TauriIPCServer] cancel message without a \
							 CorrelationID - ignoring"
						);

						return Ok(());
					},
				};

				// Scope key = (channel, correlation id). A blank channel
				// yields None: skip the registry checks but still emit the
				// completion so the caller cannot hang (graceful degradation).
				let Key = RegistryKey(&Message.channel, &ID);

				// Already-settled request: a cancel can no longer affect work.
				match Key {
					Some(ref Key) => {
						let mut Guard = match ipc_server.settled_registry.lock()
						{
							Ok(Guard) => Guard,

							Err(e) => {
								dev_log!(
									"ipc",
									"warn: [TauriIPCServer] settled registry \
									 poisoned ({}) - degrading",
									e
								);

								return Ok(());
							},
						};

						if Guard.contains(Key) {
							// Consume the tombstone: a genuinely late cancel
							// has now been handled, so the entry need not live
							// forever.
							Guard.remove(Key);

							dev_log!(
								"ipc",
								"warn: [TauriIPCServer] cancel for {} arrived \
								 after settle - ignoring",
								ID
							);

							return Ok(());
						}
					},

					None => {},
				}

				// Duplicate cancel: only the first one emits a completion.
				match Key {
					Some(ref Key) => {
						let mut Guard = match ipc_server.cancel_registry.lock()
						{
							Ok(Guard) => Guard,

							Err(e) => {
								dev_log!(
									"ipc",
									"warn: [TauriIPCServer] cancel registry \
									 poisoned ({}) - degrading",
									e
								);

								return Ok(());
							},
						};

						if Guard.contains(Key) {
							dev_log!(
								"ipc",
								"warn: [TauriIPCServer] duplicate cancel for \
								 {} - ignoring",
								ID
							);

							return Ok(());
						}

						BoundRegistry("cancel", &mut *Guard);

						Guard.insert((*Key).clone());
					},

					None => {},
				}

				// Hand the cancel to the invoke side.
				// `IPC::Cancellation::Consume` takes the in-flight entry for
				// this id and fires the family's own stop verb -
				// `search:cancel` for a ripgrep walk, `git:cancel` for
				// a spawned subprocess. A request that was admitted but has no
				// cooperative stop is flagged and finishes; the completion
				// below still settles the caller so it cannot hang.
				let Stopped = crate::IPC::Cancellation::Consume(
					&app_handle,
					&Message.channel,
					&ID,
				)
				.await;

				match Stopped {
					true => {
						dev_log!(
							"ipc",
							"[TauriIPCServer] cancel for {} reached the \
							 in-flight handler",
							ID
						);
					},

					false => {
						dev_log!(
							"ipc",
							"warn: [TauriIPCServer] cancel for {} has no \
							 in-flight handler - tombstoned for the next \
							 request",
							ID
						);
					},
				}

				let Completion = TauriIPCMessage {
					channel:Message.channel.clone(),

					data:serde_json::json!({
						"Cancelled": true,
						"CorrelationId": ID,
						"Error": "cancelled",
						"Success": false,
						"Timestamp": M!(std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							|> Map(|Each| Each.as_millis() as u64)
							|> Default),
						"Type": "response",
					}),

					sender:Some("mountain".to_string()),

					timestamp:M!(std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						|> Map(|Each| Each.as_millis() as u64)
						|> Default),
				};

				match ipc_server.EmitMessage(&Completion).await {
					Err(e) => {
						dev_log!(
							"ipc",
							"warn: [TauriIPCServer] failed to emit cancelled \
							 completion for {}: {}",
							ID,
							e
						);
					},

					Ok(_) => {},
				}

				return Ok(());
			}

			// Validate permissions before dispatching.
			match ipc_server.ValidateMessagePermissions(&Message).await {
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [TauriIPCServer] Permission validation failed \
						 for channel {}: {}",
						Message.channel,
						e
					);

					ipc_server
						.LogSecurityEvent(SecurityEvent {
							details:Some(format!("Permission denied: {}", e)),
							event_type:SecurityEventType::PermissionDenied,
							operation:Message.channel.clone(),
							timestamp:std::time::SystemTime::now(),
							user_id:Message
								.sender
								.clone()
								.unwrap_or("unknown".to_string()),
						})
						.await;

					return Err(format!("Permission denied: {}", e));
				},

				Ok(_) => {},
			}

			// Time the dispatch for RecordPerformanceMetrics.
			let start_time = std::time::Instant::now();

			// Read the correlation id and channel before the message moves
			// into the listeners: cloning the whole envelope cloned its
			// `serde_json::Value` payload for no reason.
			let CorrelationID = CorrelationIDOf(&Message);

			let Channel = Message.channel.clone();

			let result = ipc_server.IncomingMessage(Message).await;

			// Mark this (channel, correlation id) as settled on the owning
			// server, and clear any stale cancel tombstone for the same key so
			// a caller reusing an id within the channel is not suppressed by a
			// prior cancel.
			match CorrelationID {
				Some(ID) => {
					match RegistryKey(&Channel, &ID) {
						Some(Key) => {
							match ipc_server.cancel_registry.lock() {
								Ok(mut Guard) => {
									Guard.remove(&Key);
								},

								Err(e) => {
									dev_log!(
										"ipc",
										"warn: [TauriIPCServer] cancel \
										 registry poisoned ({}) - degrading \
										 on settle",
										e
									);
								},
							}

							match ipc_server.settled_registry.lock() {
								Ok(mut Guard) => {
									BoundRegistry("settled", &mut *Guard);

									if !Guard.insert(Key) {
										dev_log!(
											"ipc",
											"warn: [TauriIPCServer] duplicate \
											 settle for {} - degrading",
											ID
										);
									}
								},

								Err(e) => {
									dev_log!(
										"ipc",
										"warn: [TauriIPCServer] settled \
										 registry poisoned ({}) - degrading \
										 on settle",
										e
									);
								},
							}
						},

						None => {},
					}
				},

				None => {},
			}

			let duration = start_time.elapsed();

			ipc_server
				.RecordPerformanceMetrics(Channel, duration, result.is_ok())
				.await;

			result
		},

		None => Err("IPC Server not found in application state".to_string()),
	}
}
