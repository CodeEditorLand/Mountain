//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Completion: folding settled Operations outcomes into jobs and ledgers
//!
//! ## Contract
//!
//! - `On_Completed` reacts to one settled `Operations` entry and routes it to
//!   the plan, file or embed fold; a completion with no live flight or a stale
//!   generation is recorded as stale.
//! - `On_Plan_Settled` folds one settled plan operation into its job.
//! - `On_File_Settled` folds one settled file copy into its job and the
//!   ledgers.
//! - `On_Embed_Settled` folds one settled embed stage into its job.
//!
//! ## Limits
//!
//! - Late completions for superseded work are recorded as stale, never applied.

pub mod On_Completed;

pub mod On_Plan_Settled;

pub mod On_File_Settled;

pub mod On_Embed_Settled;
