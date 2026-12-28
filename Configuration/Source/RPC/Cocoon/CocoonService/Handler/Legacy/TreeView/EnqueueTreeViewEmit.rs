//! # LibraryMountain::RPC::Cocoon::CocoonService::TreeView::EnqueueTreeViewEmit: batches tree-view emits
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
//! `GetOrInitChannel` are private state and setup used only by `Fn`, so they
//! live in child modules beside it.

mod TreeViewChannel;

mod Channel;

mod GetOrInitChannel;

/// Enqueues one tree-view create payload for the next batched emit.
pub fn Fn(Handle:&AppHandle, Payload:Value) {

	let Ch = GetOrInitChannel::Fn(Handle);

	let _ = Ch.Sender.send((Handle.clone(), Payload));
}

use serde_json::Value;

use tauri::AppHandle;
