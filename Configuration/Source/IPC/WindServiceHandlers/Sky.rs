//! # Mountain::IPC::WindServiceHandlers::Sky: Mountain→Sky event replay
//!
//! ## What this is
//!
//! Sky bridge atoms: `ReplayEvents` handles `sky:replay-events` IPC by
//! re-emitting buffered tree-view, SCM, command and terminal events once
//! SkyBridge's listeners are installed, so nothing is dropped at boot; it
//! declares `ReplayEvents` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `ReplayEvents` owns
//!   replay.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ReplayEvents;
