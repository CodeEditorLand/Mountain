//! # MountainComposition::Tauri::Asset_Proactor::View::Snapshot: immutable point-in-time view published through Latest

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Generation: u64,

	pub Closed: bool,

	pub Jobs_In_Flight: usize,

	pub Files_In_Flight: usize,

	pub Copy_In_Flight: usize,

	pub Stage_In_Flight: usize,

	pub Pending_Files: usize,

	/// Live jobs in deterministic job-id order.
	pub Progress: Vec<Job_View>,

	pub Counters: Counters,

	/// Retained per-file ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative per-file ledger evictions.
	pub Ledger_Dropped: u64,

	/// Retained job ledger rows, oldest first.
	pub Job_Ledger: Vec<Job_Record>,

	/// Cumulative job ledger evictions.
	pub Job_Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

use crate::Tauri::Asset_Proactor::Outcome::{
	Job_Record::Struct as Job_Record,
	Record::Struct as Record,
};
use crate::Tauri::Asset_Proactor::View::{
	Counters::Struct as Counters,
	Job_View::Struct as Job_View,
};
