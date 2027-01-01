//! # LibraryMountain::IPC::ChannelServer: R5 vanilla `ChannelServer` over `MountainChannelFrame`
//!
//! ## Contract
//!
//! - Wire contract (Wind `Source/Service/TauriChannelClient.ts`): the renderer
//!   invokes `MountainChannelFrame` with either the legacy single-frame `{
//!   frame: number[] }` or the compact batch `{ batch: string }` (base64 of
//!   big-endian length-prefixed concatenated frames, `Contract::FrameBatch`);
//!   Mountain replies with `{ frame?: number[] }` for a single frame or `{
//!   batch?: string }` for a batch (every produced reply frame in request-frame
//!   arrival order, frames without a reply absent), and pushes server-initiated
//!   frames through the `MountainChannelFrame` Tauri event `{ frame: number[]
//!   }` in arrival order.
//! - `Dispatch::Command::MountainChannelFrame(App, frame: Option<Vec<u8>>,
//!   batch: Option<String>) ->
//!   Result<Contract::ChannelReply::ContractChannelReply, String>`: requires
//!   exactly one of `frame` and `batch`; the single-frame path feeds one raw
//!   frame into the managed `Server` state machine (`Server/Server.rs`),
//!   executes the matching handler (`Registry/Call.rs` /
//!   `StorageChannel/Call.rs`) through a `TauriRendererTransport` and returns
//!   the reply frame (`Initialize`, `PromiseSuccess`, `PromiseError`) when the
//!   frame produces one. The batch path decodes frames and runs each through
//!   `Dispatch::ProcessFrame::Fn` in arrival order, awaiting each handler
//!   before the next frame, then encodes every reply frame in order.
//! - `Dispatch::Publish::Fn(Transport, Channel, Event, Data)`: emits one
//!   `MountainChannelFrame` event frame per subscribed listener through the
//!   transport's `Emit` sink.
//! - `Dispatch::EmitFrame::Fn(Transport, Frame)`: the channel server's single
//!   push site; it never names `tauri::Emitter`.
//! - `Contract::NewState::Fn() -> Contract::Shared::ContractShared`: the
//!   managed `Arc<Mutex<Server>>` state; `Entry` manages it at boot when the
//!   route uses the channel server
//!   (`Route::Branch::Predicate::Uses_Channel_Server::Fn`).
//! - `MUST` refuse unknown channels (`Unknown channel: <name>`), unknown
//!   storage commands (`Method not found: storage.<command>`) and unhandled
//!   Mountain methods (`Unhandled IPC command: ...`) as `PromiseError` frames -
//!   never a silent `null`.
//! - Child modules: `VQL` (frame codec), `Protocol` (frame shapes), `Server`
//!   (state machine), `Registry` (channel table), `StorageChannel` (vanilla
//!   `storage` channel), plus the `Contract` and `Dispatch` categories.
//!
//! ## Limits
//!
//! - Executes handlers sequentially per frame; concurrent invokes from the same
//!   renderer share one mutex-guarded state. Frames within one batch are
//!   sequential, so a long handler delays later frames in that batch; a later
//!   invoke can still cancel/respond concurrently because the mutex is released
//!   while a handler awaits.
//! - Batch item/byte bounds are the Common Transport Policy limits
//!   (`TAURI_COALESCE_MAX_ITEMS`, `TAURI_COALESCE_MAX_BYTES`); a malformed or
//!   oversized batch fails the invoke with an explicit string error.
//! - Server-initiated `EventListen` on renderer channels is not exposed yet
//!   (`Request_Client` covers Promise calls).
//! - `Publish` fans out to every listener of `(Channel, Event)`; the storage
//!   scope filter in `onDidChangeStorage`'s listen arg is not applied.

pub mod Protocol;

pub mod Registry;

pub mod Server;

pub mod StorageChannel;

pub mod VQL;

pub mod Contract;

pub mod Dispatch;
