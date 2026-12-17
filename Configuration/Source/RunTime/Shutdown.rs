//! # Mountain::RunTime::Shutdown: graceful service shutdown
//!
//! ## What this is
//!
//! Graceful shutdown of every Mountain service: `Shutdown` orchestrates,
//! `ShutdownWithRecovery` continues across per-service failures, alongside
//! `DisposeTerminalsSafely`, `FlushPendingOperations`, `SaveApplicationState`
//! and `ShutdownCocoonWithRetry`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   step.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Disposeterminalssafely module.
pub mod DisposeTerminalsSafely;

/// Flushpendingoperations module.
pub mod FlushPendingOperations;

/// Saveapplicationstate module.
pub mod SaveApplicationState;

/// Shutdown module.
pub mod Shutdown;

/// Shutdowncocoonwithretry module.
pub mod ShutdownCocoonWithRetry;

/// Shutdownwithrecovery module.
pub mod ShutdownWithRecovery;
