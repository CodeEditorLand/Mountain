//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky: boot-time event replay
//!
//! ## Contract
//!
//! - `Fn::Fn(AppHandle, Arc<ApplicationRunTime>) -> Result<Value, String>`:
//!   replays retained state as `sky://*` Tauri events and returns per-category
//!   counts as JSON.
//! - `MUST` replay tree views, SCM providers/groups/resource updates, extension
//!   commands, active terminals and buffered stdout, output channels (last 200
//!   lines each), diagnostics per owner and status bar entries.
//! - `MUST NOT` emit while holding a state map guard; payloads are collected
//!   under the guard and emitted after it is released.
//!
//! ## Limits
//!
//! - Ignores emit failures; most counts include only accepted emits, but
//!   `terminalDataBytes` and `outputReplayBytes` count payload bytes regardless
//!   of emit success.
//! - Skips empty collections, empty output buffers and Native/Relay commands.
//! - `Fn::Fn` is `#[Rail::gated]`; gating is enforced by the attribute, not
//!   this file's body.
//! - `OutputReplayMaxLines::Const` caps replayed output at 200 lines per
//!   channel.
//!
//! Implementation detail: `ReplaySCMGroups::Fn`, `ReplayTerminals::Fn` and
//! `OutputReplayMaxLines::Const` are private to `Fn::Fn`; the helpers emit
//! after releasing the map guard.
//! Test harness: `Test` verifies both helpers do not hold a map guard across
//! `emit`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OutputReplayMaxLines;

pub mod Fn;

pub mod ReplaySCMGroups;

pub mod ReplayTerminals;

#[cfg(test)]
mod Test;
