//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary: closed job, lane and outcome vocabularies
//!
//! ## Contract
//!
//! - `Mode::Enum` with its `Mode::As_Str` method leaf: which stages of the
//!   materialization one job runs (`Copy`, `Materialize`) and the spelling used
//!   in ledger rows and messages.
//! - `Lane::Enum` with its `Lane::As_Str` method leaf: the bounded worker lane
//!   one operation runs on (`Copy`, `Stage`) and the spelling used in capacity
//!   messages.
//! - `Phase::Enum`: the job phase published in `Job_View::Struct`.
//! - `Record_Kind::Enum`: closed outcome vocabulary of one job or stage ledger
//!   row and of `Failure::Struct::Kind`.
//! - `File_Outcome_Kind::Enum`: closed per-file outcome vocabulary.
//!
//! ## Limits
//!
//! - Pure vocabulary; no behavior.

pub mod Mode;

pub mod Lane;

pub mod Phase;

pub mod Record_Kind;

pub mod File_Outcome_Kind;
