//! # Mountain::IPC::TauriIPCServer::ReceiveMessage
//!
//! ## What this is
//!
//! Body of `mountain_ipc_receive_message`: handles envelope-level cancellation
//! (keyed by the existing correlation id, scoped by channel, with bounded
//! cancel/settle tombstone registries of 4096 and duplicate/late-cancel
//! suppression), validates permissions, dispatches through
//! `TauriIPCServer::IncomingMessage`, records settled tombstones and
//! performance metrics.
//!
//! ## What it refuses
//!
//! - Missing server: `"IPC Server not found in application state"`; denied
//!   permissions: logged as a security event and returned as `"Permission
//!   denied: …"`; poisoned registries degrade to `Ok(())`.

use std::collections::HashSet;

use tauri::Manager;

use super::{
	SecurityEvent,
	SecurityEventType,
	TauriIPCMessage,
	TauriIPCServer,
};
use crate::dev_log;

/// D27: hard ceiling on the per-server cancel/settle tombstones. The two
/// removal sites (settle and cancel-consumption) keep the working set small;
/// this cap guarantees the sets never grow without bound even when ids are
/// never reused. On overflow the registry is cleared with a warning, so
/// duplicate detection degrades instead of the IPC server.
const RegistryLimit:usize = 4096;

/// D27: scope key for the cancel/settle registry. The message channel is the
/// per-session discriminator present on every envelope; pairing it with the
/// caller-supplied correlation id means two sessions that reuse the same id can
/// no longer see each other's tombstones. A blank channel cannot be scoped:
/// warn and return `None` so the caller degrades rather than poisoning a
/// shared entry.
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

/// D27: warn and clear a registry that reached `RegistryLimit` so it stays
/// bounded. Late/duplicate-cancel detection degrades for a single window; the
/// IPC server itself never panics.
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

				// D27: scope key = (channel, correlation id). A blank channel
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
						"CorrelationId": ID,
						"Type": "response",
						"Success": false,
						"Error": "cancelled",
						"Cancelled": true,
						"Timestamp": M!(std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							|> Map(|Each| Each.as_millis() as u64)
							|> Default),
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

			// Advanced security: Validate permissions before processing
			match ipc_server.ValidateMessagePermissions(&Message).await {
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [TauriIPCServer] Permission validation failed \
						 for channel {}: {}",
						Message.channel,
						e
					);

					// Log security event
					ipc_server
						.LogSecurityEvent(SecurityEvent {
							event_type:SecurityEventType::PermissionDenied,
							user_id:Message
								.sender
								.clone()
								.unwrap_or("unknown".to_string()),
							operation:Message.channel.clone(),
							timestamp:std::time::SystemTime::now(),
							details:Some(format!("Permission denied: {}", e)),
						})
						.await;

					return Err(format!("Permission denied: {}", e));
				},

				Ok(_) => {},
			}

			// Advanced monitoring: Track Message processing time
			let start_time = std::time::Instant::now();

			// Read the correlation id and channel before the message moves
			// into the listeners: cloning the whole envelope cloned its
			// `serde_json::Value` payload for no reason.
			let CorrelationID = CorrelationIDOf(&Message);

			let Channel = Message.channel.clone();

			let result = ipc_server.IncomingMessage(Message).await;

			// D27: mark this (channel, correlation id) as settled on the owning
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

			// Record performance metrics
			ipc_server
				.RecordPerformanceMetrics(Channel, duration, result.is_ok())
				.await;

			result
		},

		None => Err("IPC Server not found in application state".to_string()),
	}
}
