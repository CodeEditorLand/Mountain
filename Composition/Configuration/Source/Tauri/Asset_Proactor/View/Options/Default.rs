//! # MountainComposition::Tauri::Asset_Proactor::View::Options::Default: safe programmatic defaults

impl Default for super::Struct {
	fn default() -> Self {
		Self {
			Capacity: 64,

			Completion_Capacity: 256,

			Copy_Workers: 4,

			Stage_Workers: 1,

			Max_Jobs: 4,

			Max_Files: 250_000,

			Timeout: Duration::from_secs(600),

			Ledger: 128,

			Job_Ledger: 32,
		}
	}
}

use std::time::Duration;
