//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock: cross-window extension locks
//!
//! ## Contract
//!
//! - `MUST` declare `Acquire`, `Release`, `Router` and `Table` for the
//!   `extensionLock` channel (one exclusive lock per extension id across every
//!   window).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the handlers and
//!   the lock table.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `extensionLock:acquire` - wait for or grant an extension lock.
pub mod Acquire;

/// `extensionLock:release` - release or dequeue an extension lock request.
pub mod Release;

/// Routes `extensionLock:acquire` and `extensionLock:release`.
pub mod Router;

/// Process-wide extension-lock table and grant/drop helpers.
pub mod Table;
