//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions: post-install Cocoon notification
//!
//! ## Contract
//!
//! - `Fn::Fn(ToAdd, ToRemove, LanguageIDs)`: spawns a fire-and-forget task that
//!   sends `$deltaExtensions` with `{toAdd, toRemove}` and, when that succeeds,
//!   `$acceptLanguageIds` with the refreshed `{ ids }` registry and
//!   `$activateByEvent` for `onStartupFinished`, each with a
//!   `CocoonDeltaTimeoutMilliseconds::Const` (10 s) timeout.
//! - `MUST` return immediately without awaiting the RPCs.
//! - Refuses missing Cocoon or RPC failures by logging and swallowing them; the
//!   activation burst is skipped when `$deltaExtensions` fails (mechanism:
//!   `match` on `Result`).
//!
//! ## Limits
//!
//! - Does not retry or report failures to the caller.
//! - Fires only `onStartupFinished`, not `*`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CocoonDeltaTimeoutMilliseconds;

pub mod Fn;
