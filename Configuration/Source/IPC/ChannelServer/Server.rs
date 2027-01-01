//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer: the R5 channel server state machine
//!
//! ## Contract
//!
//! - `Server::ServerServer::new()`: fresh connection state (no context yet).
//! - `Begin(Frame: &[u8]) -> Result<Begin, String>`: consumes one raw frame:
//!   - the first frame is the client `ctx`; it stores the context and returns
//!     `Begin::Reply(Encode_Initialize())`;
//!   - a `Promise` request returns `Begin::Call { Kind: Promise, .. }` and the
//!     caller answers with `Finish_Promise`;
//!   - an `EventListen` request returns `Begin::Call { Kind: EventListen, .. }`
//!     and the caller answers with `Finish_EventListen` (registering the
//!     listener or refusing an unknown channel);
//!   - `PromiseCancel`/`EventDispose` drop the matching promise/listener and
//!     return `Begin::None`;
//!   - client responses (`Initialize`, `PromiseSuccess`, `PromiseError`,
//!     `PromiseErrorObj`) update `Client_Ready` / `Client_Responses` and return
//!     `Begin::None`.
//! - `Finish_Promise(ID, Result) -> Vec<u8>`: encodes `PromiseSuccess` (201) or
//!   `PromiseError` (202, `Unknown channel` name for an unknown channel).
//! - `Finish_EventListen(ID, Channel, Event) -> Option<Vec<u8>>`: registers the
//!   listener for a known channel (returns `None`) or returns a `PromiseError`
//!   frame `{ name: "Unknown channel", message: "Channel name '<x>' is not
//!   registered" }`.
//! - `Publish(Channel, Event, Data) -> Vec<Vec<u8>>`: one `EventFire` (204)
//!   frame per matching listener.
//! - `Request_Client(Channel, Command, Arg) -> (ID, Vec<u8>)`: encodes a
//!   server-initiated `Promise` request to a renderer channel;
//!   `Take_Client_Response(ID) -> Option<Result<Value, String>>` reads the
//!   answer once it arrives.
//! - `Dispose()`: clears listeners, in-flight promises and pending client
//!   responses.
//! - `MUST` keep the protocol shapes byte-exact (`Protocol.rs`); no
//!   Wind-private framing.
//!
//! ## Limits
//!
//! - Does not run the vanilla 1s unknown-channel timeout: an unknown channel is
//!   refused immediately by `Finish_EventListen` / the caller's
//!   `Finish_Promise`.
//! - Server-initiated `EventListen` on renderer channels is not exposed; only
//!   `Request_Client` (Promise) is.
//! - Holds no `AppHandle`: callers execute handlers and emit the returned
//!   frames through `MountainChannelFrame`.

pub mod CallKind;

pub mod Begin;

pub mod Listener;

pub mod Server;
