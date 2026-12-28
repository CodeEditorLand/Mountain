//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Test::RetainsBoundedConsoleLines: bounded debug console retention

/// The console buffer keeps at most `MaxRetainedConsoleLines` lines (oldest
/// evicted first) and drops the buffer when its session unregisters, in both
/// the legacy map and the `ReactorDebug` session reactor.
#[tokio::test]
async fn retains_bounded_console_lines_and_drops_on_unregister() {

	use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugSessionEntry::Struct as DebugSessionEntry,
		DebugState::{MaxRetainedConsoleLines, Struct as DebugState},
	};

	let State = DebugState::default();

	let Entry = DebugSessionEntry {
		ChildPID:None,

		DebugType:"node".to_string(),

		SessionID:"bounded".to_string(),

		SideCarIdentifier:"cocoon-main".to_string(),

		StdinSender:None,
	};

	#[cfg(not(feature = "ReactorDebug"))]
	let Registered = State.RegisterDebugSession(Entry);

	#[cfg(feature = "ReactorDebug")]
	let Registered = State.RegisterDebugSession(Entry).await;

	assert!(Registered.is_ok());

	let Max = MaxRetainedConsoleLines::Value;

	let Total = Max + 3;

	for Index in 0..Total {
		let Output = Index.to_string();

		#[cfg(not(feature = "ReactorDebug"))]
		let Snapshot = State.AppendDebugConsole("bounded", "console", &Output);

		#[cfg(feature = "ReactorDebug")]
		let Snapshot =
			State.AppendDebugConsole("bounded", "console", &Output).await;

		let Lines = Snapshot["lines"].as_array().expect("console lines");

		assert_eq!(Lines.len(), (Index + 1).min(Max));

		assert_eq!(
			Lines.last().unwrap()["output"],

			serde_json::json!(Index.to_string())
		);
	}

	let Snapshot = State.GetDebugConsole("bounded").expect("console snapshot");

	let Lines = Snapshot["lines"].as_array().expect("console lines");

	assert_eq!(Lines.len(), Max);

	assert_eq!(Lines[0]["output"], serde_json::json!("3"));

	assert_eq!(
		Lines[Max - 1]["output"],

		serde_json::json!((Total - 1).to_string())
	);

	#[cfg(not(feature = "ReactorDebug"))]
	let Removed = State.UnregisterDebugSession("bounded");

	#[cfg(feature = "ReactorDebug")]
	let Removed = State.UnregisterDebugSession("bounded").await;

	assert!(Removed.is_some());

	assert!(State.GetDebugConsole("bounded").is_none());

	assert!(State.GetAllDebugConsoles().is_empty());
}
