//! # LibraryMountain::RPC::CocoonService::TreeView::EnqueueTreeViewEmit: batches tree-view emits
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Payload>) -> ()`: sends `(AppHandle, Payload)` to a
//!   lazily spawned flusher; the flusher drains, waits 16 ms, drains stragglers
//!   and emits one `sky://tree-view/create` event with `{views: [...]}` per
//!   batch.
//! - `MUST` spawn the flusher at most once (mechanism: `OnceLock`).
//! - `MUST NOT` spawn a task per call (mechanism: one unbounded channel).
//!
//! ## Limits
//!
//! - Does not report send or emit failures: send errors are discarded and emit
//!   errors are logged.
//! - Does not preserve ordering beyond channel FIFO order across the 16 ms
//!   window.
//! - Uses the `AppHandle` of the first item in a batch for the emit.
//!
//! Implementation detail: `TreeViewChannel`, `Channel` and
//! `GetOrInitChannel` are private state and setup used only by `Fn`.
use std::sync::OnceLock;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use Common::IPC::SkyEvent;

use crate::dev_log;

/// State of the tree-view emit batcher: the sender to the flusher task.
struct TreeViewChannel {
	/// Channel carrying each `(AppHandle, Value)` emit request.
	Sender:UnboundedSender<(AppHandle, Value)>,
}

/// Process-wide lazy batcher state, initialized on the first emit.
static Channel:OnceLock<TreeViewChannel> = OnceLock::new();

/// Returns the batched sender, spawning the flusher task on first call.
fn GetOrInitChannel(Handle:&AppHandle) -> &'static TreeViewChannel {
	Channel.get_or_init(|| {
		let (Tx, mut Rx) = unbounded_channel::<(AppHandle, Value)>();

		let Event_Name = SkyEvent::Enum::TreeViewCreate.AsStr().to_string();

		tokio::spawn(async move {
			let mut Buffer:Vec<(AppHandle, Value)> = Vec::with_capacity(64);

			loop {
				match Rx.recv().await {
					None => break,
					Some(Item) => Buffer.push(Item),
				}

				Rx.recv_many(&mut Buffer, 4096).await;

				tokio::time::sleep(std::time::Duration::from_millis(16)).await;

				Rx.recv_many(&mut Buffer, 4096).await;

				match Buffer.is_empty() {
					true => continue,
					false => {},
				}

				let Handle = Buffer[0].0.clone();

				let Views:Vec<Value> =
					Buffer.drain(..).map(|(_, V)| V).collect();

				let Count = Views.len();

				match Handle.emit(&Event_Name, json!({ "views": Views })) {
					Ok(()) => {
						dev_log!(
							"sky-emit",
							"[SkyEmit] ok channel={} batch={}",
							Event_Name,
							Count
						)
					},
					Err(E) => {
						dev_log!(
							"sky-emit",
							"[SkyEmit] fail channel={} batch={} error={}",
							Event_Name,
							Count,
							E
						)
					},
				}
			}
		});

		TreeViewChannel { Sender:Tx }
	})
}

/// Enqueues one tree-view create payload for the next batched emit.
pub fn Fn(Handle:&AppHandle, Payload:Value) {
	let Ch = GetOrInitChannel(Handle);

	let _ = Ch.Sender.send((Handle.clone(), Payload));
}
