//! # LibraryMountain::IPC::ChannelServer: R5 vanilla `ChannelServer` over `MountainChannelFrame`
//!
//! ## Contract
//!
//! - Wire contract (Wind `Source/Service/TauriChannelClient.ts`): the renderer
//!   invokes `MountainChannelFrame` with `{ frame: number[] }`; Mountain
//!   replies with `{ frame?: number[] }` and pushes server-initiated frames
//!   through the `MountainChannelFrame` Tauri event `{ frame: number[] }`.
//! - `Dispatch::Command::MountainChannelFrame(App, Frame: Vec<u8>) ->
//!   Result<Contract::ChannelReply::Struct, String>`: feeds one raw frame into
//!   the managed `Server` state machine (`Server/Server.rs`), executes the
//!   matching handler (`Registry/Call.rs` / `StorageChannel/Call.rs`) through
//!   a `TauriRendererTransport` and returns the reply frame (`Initialize`,
//!   `PromiseSuccess`, `PromiseError`) when the frame produces one.
//! - `Dispatch::Publish::Fn(Transport, Channel, Event, Data)`: emits one
//!   `MountainChannelFrame` event frame per subscribed listener through the
//!   transport's `Emit` sink.
//! - `Dispatch::EmitFrame::Fn(Transport, Frame)`: the channel server's single
//!   push site; it never names `tauri::Emitter`.
//! - `Contract::NewState::Fn() -> Contract::Shared::Type`: the managed
//!   `Arc<Mutex<Server>>` state; `Entry`
//!   manages it at boot when the route uses the channel server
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
//! - Executes handlers sequentially per frame; concurrent frames from the same
//!   renderer share one mutex-guarded state.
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
