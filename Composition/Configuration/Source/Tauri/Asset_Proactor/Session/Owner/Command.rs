//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Command: plan start, admission, cancellation and supersede
//!
//! ## Contract
//!
//! - `Plan_Command` handles `Protocol::Command::Enum::Plan`: one stage-lane
//!   operation computing the pure plan.
//! - `Admit` admits one job (or joins the live job with the same key), or
//!   refuses it explicitly when a bound is reached.
//! - `Cancel_Job` cancels one live job: stop dispatching, abandon pending files
//!   and ask `Operations` to cancel every in-flight entry of the job.
//! - `Supersede` supersedes every live job and in-flight operation: reply to
//!   waiters, record job rows and ask `Operations` to cancel the drained
//!   entries.
//!
//! ## Limits
//!
//! - Admission never waits; refusals are counted and typed.

pub mod Plan_Command;

pub mod Admit;

pub mod Cancel_Job;

pub mod Supersede;
