//! # MountainComposition::Tauri::Asset_Proactor::Test::MaterializeMatchesSynchronousTreeAndSecondRunSkipsEverything: materialize matches the synchronous tree and the second run skips everything

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("parity");

	// 1. The default synchronous path (LAND_REACTOR_ASSETS is unset).
	crate::Tauri::Materialize_Static_Application_At::Fn(&Base)
		.expect("sync materialize");

	let Sync_Tree = Tree(&Base.join("Target/frontend"));

	let Sync_Manifest =
		std::fs::read(Base.join("Target/asset-manifest.json"))
			.expect("sync manifest");

	assert!(!Sync_Tree.is_empty(), "fixture produces files");

	assert!(
		Sync_Tree
			.iter()
			.all(|(Path, _)| !Path.starts_with("Static/ignored")),
		"Sky/Target/Static is excluded from the plan"
	);

	// 2. Reset the target and run the same plan through the proactor.
	std::fs::remove_dir_all(Base.join("Target")).expect("reset target");

	let Events: Arc<Std_Mutex<Vec<Event>>> =
		Arc::new(Std_Mutex::new(Vec::new()));

	let Sink = Arc::clone(&Events);

	let Handle = Start(Options::default(), move |Event| {
		Sink.lock().unwrap_or_else(|Each| Each.into_inner()).push(Event);
	});

	let Report =
		Handle.Materialize(&Base).await.expect("proactor materialize");

	assert_eq!(
		Report.Copied,
		Sync_Tree.len(),
		"first proactor run copies every planned file"
	);

	assert_eq!(Report.Skipped_Unchanged, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Files.len(), Sync_Tree.len());

	assert!(Report.Embedded.is_some(), "Materialize runs the embed stage");

	assert_eq!(
		Tree(&Base.join("Target/frontend")),
		Sync_Tree,
		"byte-identical materialized tree"
	);

	assert_eq!(
		std::fs::read(Base.join("Target/asset-manifest.json"))
			.expect("proactor manifest"),
		Sync_Manifest,
		"byte-identical asset manifest"
	);

	// Progress events were delivered in order: Planned, Started, one
	// File_Settled per file, Stage_Started and Settled.
	let Observed =
		Events.lock().unwrap_or_else(|Each| Each.into_inner()).clone();

	assert!(matches!(Observed.first(), Some(Event::Planned { .. })));

	assert!(
		Observed
			.iter()
			.filter(|Each| matches!(Each, Event::File_Settled { .. }))
			.count()
			== Sync_Tree.len()
	);

	assert!(Observed.iter().any(|Each| {
		matches!(Each, Event::Stage_Started { Embed: true, .. })
	}));

	assert!(Observed.iter().any(|Each| {
		matches!(
			Each,
			Event::Settled { Outcome: Record_Kind::Completed, .. }
		)
	}));

	// 3. The second run is fully incremental: every file is skipped and
	// its mtime is preserved.
	let Sample = Base.join("Target/frontend/index.html");

	let Before = std::fs::metadata(&Sample)
		.expect("meta")
		.modified()
		.expect("mtime");

	let Second = Handle
		.Materialize(&Base)
		.await
		.expect("second proactor materialize");

	assert_eq!(Second.Copied, 0);

	assert_eq!(Second.Skipped_Unchanged, Sync_Tree.len());

	assert_eq!(Second.Bytes_Copied, 0);

	assert_eq!(
		std::fs::metadata(&Sample)
			.expect("meta")
			.modified()
			.expect("mtime"),
		Before,
		"unchanged file keeps its mtime"
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Jobs_Completed, 2);

	assert_eq!(View.Counters.Files_Copied as usize, Sync_Tree.len());

	assert_eq!(View.Counters.Files_Skipped as usize, Sync_Tree.len());

	assert_eq!(View.Jobs_In_Flight, 0);

	assert_eq!(View.Files_In_Flight, 0);

	assert_eq!(View.Pending_Files, 0);

	assert!(View.Progress.is_empty());

	assert_eq!(View.Job_Ledger.len(), 2);

	assert!(
		View.Job_Ledger
			.iter()
			.all(|Each| Each.Outcome == Record_Kind::Completed)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::sync::{Arc, Mutex as Std_Mutex};

use super::{Fixture::Fn as Fixture, Tree::Fn as Tree};
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
