//! # LibraryMountain::Binary::Host::SingleInstance::Listen: primary accept loop
//!
//! ## Contract
//!
//! - `Set::Fn(<TcpListener>, <Token>)`: stores the primary's listener and
//!   handshake token before `Start::Fn` spawns the accept thread.
//! - `Start::Fn() -> bool`: takes the stored listener and spawns the named
//!   `MountainSingleInstance` thread; returns `true` only when the thread was
//!   spawned. Returns `false` when no listener was published or the thread
//!   could not be spawned, so `Startup::Claim::Fn` can release the lockfile
//!   rather than leave a primary that cannot accept forwarded argv.
//! - `MUST` start the accept thread before the Tauri app exists: the thread
//!   only parses forwarded argv and queues targets through
//!   `Deliver::Submit::Fn`, which does not need an `AppHandle`. That keeps the
//!   acknowledgement window independent of startup duration.
//! - Each connection reads one JSON line `{ token, args }`, verifies the token,
//!   converts args through `DeepLink::Parse::Forwarded::Fn`, queues the targets,
//!   requests a show/focus of the primary's `main` window, and replies
//!   `{ "ok": true }`; an invalid token or malformed line replies
//!   `{ "ok": false }`.
//! - Refuses to block the accept loop forever: read/write timeouts are bounded.
//!
//! ## Limits
//!
//! - Connections are handled sequentially on one thread; a local client that
//!   stalls is dropped after the read timeout.
//! - Does not deliver events itself; `Deliver` waits for the workbench's
//!   Restored phase before emitting.
//! - A listener that has not been stored is never recreated; the caller falls
//!   back to normal boot.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Stored primary listener.
pub mod Listener;

/// Stored handshake token.
pub mod Token;

/// Accessor for the listener slot.
pub mod ListenerSlot;

/// Store the listener and token.
pub mod Set;

/// Spawn the accept thread.
pub mod Start;

/// Accept forwarded connections.
pub mod AcceptLoop;

/// Handle one forwarded connection.
pub mod Handle;
