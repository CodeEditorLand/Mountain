//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Job: job settlement, abort and post-copy finish
//!
//! ## Contract
//!
//! - `Finalize_Job` removes one live job, replies to its waiters and records
//!   its outcome.
//! - `Abort_Job` stops a job from dispatching more files and settles it once no
//!   copy is still in flight; the first failure recorded wins.
//! - `Finish_Files` moves a job whose files all settled on to the embed stage
//!   or to settlement.
//!
//! ## Limits
//!
//! - Settlement is driven only by admitted `Operations` completions.

pub mod Finalize_Job;

pub mod Abort_Job;

pub mod Finish_Files;
