//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire: `extensionLock:acquire` handler
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(Arguments) -> Result<Value, String>`: grants the lock
//!   for the extension id to the request id immediately when free, otherwise
//!   queues the request and resolves `null` once `Release` hands the lock over.
//! - `MUST` accept both the plain `[requestId, extensionId]` shape and the
//!   desktop main-process proxy shape `[windowId, requestId, extensionId]` (VS
//!   Code's `ProxyChannel.toService` prepends the window context to the method
//!   arguments) (mechanism: `Lookup::Request_Triple::Fn`).
//! - `Lifecycle::Release_Window::Fn(<windowId>)`: releases every lock and
//!   waiter owned by one window; the Binary window-close lifecycle calls it so
//!   a closed window cannot keep an extension lock forever.
//! - `MUST NOT` allow two concurrent holders for one extension id (mechanism:
//!   `Table::Held` stores one request id).
//! - `MUST` remove a dropped waiter and release a lock granted but never
//!   observed to the next waiter (mechanism:
//!   `Contract::Guard::ContractGuardRow` `Drop`).
//! - Refuses a missing or non-string `requestId` or `extensionId` with a
//!   parameter error (mechanism: `Result` via `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not validate that the extension id exists.
//! - Does not persist locks across process restarts.
//!
//! Implementation detail: Guard is a private drop guard used only by Fn.
//! Test harness: the Test module proves exclusive grant and cancellation
//! cleanup; test names stay identities.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Lookup;

pub mod Dispatch;

pub mod Lifecycle;

#[cfg(test)]
mod Test;
