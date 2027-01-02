//! # MountainComposition::Tauri::Asset_Proactor::Protocol: typed session commands and transition events
//!
//! ## Contract
//!
//! - `Event::Enum`: closed transition vocabulary emitted through the actor
//!   `Outbox` (`Planned`, `Started`, `Coalesced`, `File_Settled`,
//!   `Stage_Started`, `Settled`, `Stale`, `Rejected`, `Invalidated`,
//!   `Shutdown`).
//! - `Command::Enum`: typed commands accepted by the session actor (`Plan`,
//!   `Start`, `Submit`, `Cancel`, `Invalidate`, the internal `Completed`
//!   completion and `Shutdown`); each caller request carries its typed oneshot
//!   reply.
//!
//! ## Limits
//!
//! - The actor loop never blocks; every command is handled synchronously and
//!   blocking work is submitted to `Operations`.

pub mod Event;

pub mod Command;
