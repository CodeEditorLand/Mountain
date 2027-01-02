//! # MountainComposition::Tauri::Asset_Proactor::Protocol::Event: typed transition event emitted through the actor outbox

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The plan walk finished; `Files` copy operations will be dispatched.
	Planned { Job: u64, Op: RequestKey, Files: usize, Bytes: u64 },

	/// The first file copy of the job is about to be dispatched.
	Started { Job: u64, Base: PathBuf, Mode: Mode, Files: usize },

	/// A request joined an existing live job.
	Coalesced { Job: u64, Base: PathBuf, Mode: Mode },

	/// One file copy settled.
	File_Settled {
		Job: u64,

		Destination: String,

		Outcome: File_Outcome_Kind,

		Bytes: u64,
	},

	/// The embed stage of a job was admitted.
	Stage_Started { Job: u64, Op: RequestKey, Embed: bool },

	/// A job settled (completed, failed, cancelled, timed out or
	/// invalidated).
	Settled {
		Job: u64,

		Base: PathBuf,

		Mode: Mode,

		Outcome: Record_Kind,

		Copied: usize,

		Skipped_Unchanged: usize,

		Failed: usize,

		Bytes_Copied: u64,

		Message: Option<String>,
	},

	/// A completion arrived for an operation key or generation no longer
	/// live.
	Stale { Op: RequestKey },

	/// An admission was refused by a bound, a lane or shutdown.
	Rejected { Base: PathBuf, Mode: Mode },

	/// Invalidate superseded every live job and bumped the generation.
	Invalidated { Generation: u64, Superseded_Jobs: usize },

	/// Graceful shutdown completed.
	Shutdown { Cancelled_Jobs: usize },
}

use std::path::PathBuf;

use ::Reactor::RequestSlab::RequestKey;

use crate::Tauri::Asset_Proactor::Vocabulary::{
	File_Outcome_Kind::Enum as File_Outcome_Kind,
	Mode::Enum as Mode,
	Record_Kind::Enum as Record_Kind,
};