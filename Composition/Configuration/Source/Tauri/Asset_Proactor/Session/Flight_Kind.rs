//! # MountainComposition::Tauri::Asset_Proactor::Session::Flight_Kind: one in-flight operation's owner metadata variants

/// One in-flight operation's owner metadata.
pub(super) enum Enum {
	Plan_Only {
		Reply: oneshot::Sender<Result<Plan, Failure>>,
	},

	Job_Plan {
		Job: u64,
	},

	Job_File {
		Job: u64,

		Index: usize,

		Destination: String,

		Source: PathBuf,

		Bytes: u64,
	},

	Job_Embed {
		Job: u64,
	},
}

use std::path::PathBuf;

use tokio::sync::oneshot;

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
