//! # MountainComposition::Tauri::Asset_Proactor::Test::OptionsNormalizeClampsEveryBound: options normalization clamps every bound to its minimum

#[test]
fn Fn() {
	let Options = Options {
		Capacity: 0,

		Completion_Capacity: 0,

		Copy_Workers: 0,

		Stage_Workers: 0,

		Max_Jobs: 0,

		Max_Files: 0,

		Timeout: Duration::ZERO,

		Ledger: 99_999,

		Job_Ledger: 99_999,
	}
	.Normalized();

	assert_eq!(Options.Capacity, 1);

	assert_eq!(Options.Completion_Capacity, 1);

	assert_eq!(Options.Copy_Workers, 1);

	assert_eq!(Options.Stage_Workers, 1);

	assert_eq!(Options.Max_Jobs, 1);

	assert_eq!(Options.Max_Files, 1);

	assert_eq!(Options.Ledger, 1024);

	assert_eq!(Options.Job_Ledger, 256);

	let Defaults = Options::default();

	assert!(
		(1..=Hosted::Execution::Topology::MAX_WORKER_THREADS)
			.contains(&Defaults.Copy_Workers)
	);

	assert!(
		(1..=Hosted::Execution::Topology::MAX_WORKER_THREADS)
			.contains(&Defaults.Stage_Workers)
	);

	assert!((1..=16).contains(&Defaults.Max_Jobs));

	assert!(Defaults.Ledger <= 1024);

	assert!(Defaults.Job_Ledger <= 256);
}

use std::time::Duration;

use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
