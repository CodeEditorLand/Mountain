//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Dispatch: non-blocking dispatch of copy and stage work
//!
//! ## Contract
//!
//! - `Dispatch` runs the copy and stage fills unless the session is closed.
//! - `Dispatch_Copy` fills the copy lane from the round-robin job queue.
//! - `Dispatch_Stage` fills the stage lane with jobs awaiting the embed stage.
//!
//! ## Limits
//!
//! - Dispatch never waits: a full lane, missing `Operations` handle or capacity
//!   refusal is a counted, typed abort.

pub mod Dispatch;

pub mod Dispatch_Copy;

pub mod Dispatch_Stage;
