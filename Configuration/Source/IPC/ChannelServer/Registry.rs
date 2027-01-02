//! # LibraryMountain::IPC::ChannelServer::Registry: vanilla channel to Mountain dispatch
//!
//! ## Contract
//!
//! - `Channels::Const`: sorted `(vanilla channel, Mountain IPC prefix)` table.
//!   Only the vanilla `localFilesystem` channel differs: it maps to Mountain's
//!   `file` prefix, while every other channel (including `diagnostics`) keeps
//!   its name.
//! - `Prefix::Fn(Channel) -> Option<&'static str>`: the Mountain prefix, or
//!   `None` for an unregistered channel.
//! - `Method::Fn(Channel, Command) -> Option<String>`: `"{prefix}:{command}"`.
//! - `Call::Fn(Transport, Channel, Command, Arg) ->
//!   Result<Reply::RegistryReplyRow, String>`:
//!   - `storage` -> `StorageChannel::Call::Fn` (vanilla command names,
//!     two-scope provider), returning its `Value` plus the `onDidChangeStorage`
//!     change list as `Published` events;
//!   - every mapped channel ->
//!     `Operations::DispatchRendererMethod::Fn(Transport, "{prefix}:{command}",
//!     Arguments, None)` where `Arguments` is `Arg` when it is an array, `[]`
//!     when `null`/`undefined`, `[Arg]` otherwise;
//!   - unmapped channel -> `Err("Unknown channel: <channel>")`.
//! - `Transport: &dyn RendererTransport`: the channel path carries the
//!   transport, not a Tauri handle; `Registry` never names `tauri`.
//! - `Reply::RegistryReplyRow { Value, Events }` /
//!   `Published::RegistryPublished { Channel, Event, Data }`: the JSON reply
//!   and the server-pushed channel events to publish after it.
//! - `HasChannel::Fn(Channel) -> bool`.
//! - `MUST` refuse unknown channels and unmapped methods explicitly - never a
//!   silent `null` (mechanism: `Result`/`Err`).
//!
//! ## Limits
//!
//! - Does not implement channels whose Mountain prefix has no handler yet;
//!   `mountain_ipc_invoke` returns its `Unhandled` error, which surfaces as a
//!   `PromiseError` frame (`Method not found` on the renderer).
//! - Command names pass through unchanged; only `storage` translates vanilla
//!   names (`getValue`, `updateItems`, ...).
//! - `onDidChangeStorage` is emitted only for writes made through this channel.
//!
//! ## Categories
//!
//! - `Mapping` groups the channel table and lookup helpers: `Channels`,
//!   `KnownUnserved`, `RendererChannels`, `Prefix`, `HasChannel`, `Method` and
//!   `Requested`. `RendererChannels::Const()` and `KnownUnserved::Const()` are
//!   projections over the generated `HandlerRegistry::STOCK_CHANNELS` rows;
//!   `Requested::Classify`/`Requested::Gaps` own the requested-channel gate.
//! - `Dispatch` groups reply shapes and dispatch: `Published`, `Reply`,
//!   `ArgumentsOf` and `Call`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Registry::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Mapping;

pub mod Dispatch;

pub use Mapping::*;
pub use Dispatch::*;
