//! # Mountain::IPC::WindServiceHandlers::ExtensionLock: cross-window extension locks
//!
//! ## What this is
//!
//! Handlers for the `extensionLock` channel: the main-process half of VS
//! Code's `IExtensionLockService`, one exclusive lock per extension id granted
//! in request order across every window (`acquire(requestId, extensionId)`
//! resolves once the request holds the lock; `release(requestId)` frees it and
//! hands it to the next queued request). It declares `Acquire`, `Release`,
//! `Router` and `Table`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.

pub mod Acquire;

pub mod Release;

pub mod Router;

pub mod Table;
