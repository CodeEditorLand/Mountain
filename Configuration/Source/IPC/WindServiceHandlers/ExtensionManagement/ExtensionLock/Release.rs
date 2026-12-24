//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Release: `extensionLock:release` handler
//!
//! ## Contract
//!
//! - `Fn::Fn(Arguments) -> Result<Value, String>`: removes the request id from
//!   every queue; when it holds a lock, clears the holder and hands the lock to
//!   the next waiter; answers `null`.
//! - `MUST` accept both `[requestId]` and the desktop main-process proxy shape
//!   `[windowId, requestId]` (mechanism: `Request_ID::Fn`).
//! - `MUST` drop table entries with no holder and no waiters.
//! - Refuses a missing or non-string `requestId` with a parameter error
//!   (mechanism: `Result` via `ok_or_else`); a release for an unknown or
//!   non-holding request is a no-op success.
//!
//! ## Limits
//!
//! - Does not verify that the request ever acquired a lock.
//! - Scans every extension entry on each release.
//!
//! Implementation detail: `Request_ID::Fn` is a private helper used only by
//! `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Request_ID;

pub mod Fn;
