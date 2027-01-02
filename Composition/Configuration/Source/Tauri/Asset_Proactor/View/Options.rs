//! # MountainComposition::Tauri::Asset_Proactor::View::Options: bounds, lanes and deadline of one asset materialization session

/// Bounds, lanes and deadline of one asset materialization session.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum concurrent per-file copy operations in `Lane::Copy` (clamped
	/// `1..=Hosted::Execution::Topology::MAX_WORKER_THREADS`).
	pub Copy_Workers: usize,

	/// Maximum concurrent plan/embed operations in `Lane::Stage` (clamped
	/// `1..=Hosted::Execution::Topology::MAX_WORKER_THREADS`).
	pub Stage_Workers: usize,

	/// Maximum live jobs (clamped `1..=16`).
	pub Max_Jobs: usize,

	/// Maximum planned files per job (clamped `1..=1_000_000`).
	pub Max_Files: usize,

	/// Total deadline of one operation: the plan walk, one file copy, or the
	/// embed stage.
	pub Timeout: Duration,

	/// Bounded per-file outcome ledger capacity (`0..=1024`; zero retains
	/// nothing and counts every record as dropped).
	pub Ledger: usize,

	/// Bounded job outcome ledger capacity (`0..=256`; zero retains nothing).
	pub Job_Ledger: usize,
}

pub mod Default;

pub mod Normalized;

pub mod From_Env;

use std::time::Duration;
