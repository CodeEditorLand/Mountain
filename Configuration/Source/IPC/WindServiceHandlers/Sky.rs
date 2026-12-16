//! Sky bridge atoms - Mountain→Sky event replay handlers.
//!
//! `ReplayEvents` - `sky:replay-events` IPC: re-emits all buffered
//! tree-view, SCM, command, and terminal events after SkyBridge's
//! listeners are installed so nothing is silently dropped at boot.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ReplayEvents;
