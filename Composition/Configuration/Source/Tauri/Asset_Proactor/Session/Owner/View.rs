//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::View: published view and ledger bookkeeping
//!
//! ## Contract
//!
//! - `Publish` rebuilds the immutable `Snapshot` and publishes it through
//!   `Latest`.
//! - `Record_File` and `Record_Job` append bounded ledger rows.
//! - `Stale` records a completion for a stale or unknown operation.
//!
//! ## Limits
//!
//! - Every transition calls `Publish`; no reader sees partial state.

pub mod Publish;

pub mod Record_File;

pub mod Record_Job;

pub mod Stale;
