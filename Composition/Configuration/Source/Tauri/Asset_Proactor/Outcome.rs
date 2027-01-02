//! # MountainComposition::Tauri::Asset_Proactor::Outcome: typed results, failures and bounded ledger rows
//!
//! ## Contract
//!
//! - `File_Record::Struct`: per-file outcome of one settled copy operation;
//!   `File_Record::File_Record_From::Fn` folds one settled `Operations` outcome
//!   into that row.
//! - `Report::Struct`: typed result of one materialization job;
//!   `Report::Empty::Fn` builds the zero-counter report used for refusals
//!   before a job exists.
//! - `Failure::Struct`: typed refusal or failure of one plan or materialization
//!   request; `Failure::Refused::Fn` builds a refusal before any job state
//!   existed; `Failure::ImplDisplay` and `Failure::ImplError` implement
//!   `std::fmt::Display` and `std::error::Error`.
//! - `Record::Struct` and `Job_Record::Struct`: bounded per-file and per-job
//!   outcome-ledger rows.
//!
//! ## Limits
//!
//! - Rows hold outcome summaries and messages only, never file contents; the
//!   full `Report::Struct.Files` is returned to the waiting caller.

pub mod File_Record;

pub mod Report;

pub mod Failure;

pub mod Record;

pub mod Job_Record;
