//! # MountainComposition::Tauri::Asset_Proactor::Test::PlanCommandExpandsSourcesDeterministicallyAndSkipsWithoutSky: the plan command expands sources deterministically and skips without Sky

#[tokio::test]
async fn Fn() {
	let (Root, Base) = Fixture("plan");

	let Handle = Start(Options::default(), |_| {});

	let Planned = Handle.Plan(&Base).await.expect("plan");

	let Plan::Ready(Ready) = Planned else {
		panic!("expected a ready plan");
	};

	assert_eq!(Ready.Target, Base.join("Target/frontend"));

	assert_eq!(
		Ready.Total_Bytes,
		Ready.Files.iter().map(|Each| Each.Bytes).sum::<u64>()
	);

	assert!(
		Ready
			.Files
			.windows(2)
			.all(|Pair| Pair[0].Destination < Pair[1].Destination),
		"files are sorted by destination"
	);

	assert!(Ready.Files.iter().any(|Each| {
		Each.Destination == "Static/Application/vs/workbench/nested.js"
	}));

	assert!(Ready.Files.iter().any(|Each| {
		Each.Destination == "Static/node_modules/xterm/index.js"
	}));

	assert!(
		Ready.Files.iter().any(|Each| {
			Each.Destination == "Static/node_modules.asar/xterm/index.js"
		}),
		"node_modules is materialized under both names"
	);

	assert!(
		Ready.Files.iter().all(|Each| {
			!Each.Destination.starts_with("Static/ignored")
		})
	);

	assert!(!Ready.Target.exists(), "planning is read-only");

	std::fs::remove_dir_all(Root.join("Sky/Target")).expect("remove sky");

	assert_eq!(
		Handle.Plan(&Base).await.expect("skip plan"),
		Plan::Skipped(Skip_Reason::No_Sky_Target)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use super::Fixture::Fn as Fixture;
use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
use crate::Tauri::Asset_Plan::{Plan, Skip as Skip_Reason};
