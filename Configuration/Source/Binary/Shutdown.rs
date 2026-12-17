//! # Mountain::Binary::Shutdown: graceful shutdown sequences
//!
//! ## What this is
//!
//! Graceful shutdown for the Mountain binary, called from Tauri's
//! `on_window_event`/`CloseRequested` handler: `Exit` drains pending tasks
//! and shuts down the Tokio runtime, `RuntimeShutdown` and
//! `SchedulerShutdown` flush the scheduler queue and cancel outstanding
//! timers.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   shutdown.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Drain pending tasks and shut down the Tokio runtime.
pub mod Exit;

pub mod RuntimeShutdown;

/// Flush the task scheduler queue and cancel outstanding timers.
pub mod SchedulerShutdown;
