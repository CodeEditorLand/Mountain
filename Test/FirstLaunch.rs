//! # Mountain::Test::FirstLaunch: packaged-app first-launch smoke
//!
//! ## Contract
//!
//! - `First_Launch_Opens_Index`: when a built Mountain binary exists (env
//!   `MOUNTAIN_APP_BINARY`, else `Land/Target/debug/bundle/macos/Mountain.app/
//!   Contents/MacOS/Mountain`, else `Element/Mountain/Target/debug/bundle/
//!   macos/Mountain.app/Contents/MacOS/Mountain`), spawns it with `LandRoute`
//!   and `LandProfile` removed, waits up to 12 s for the localhost listener,
//!   kills it and asserts: the process stayed alive until the check, the
//!   captured output has no `asset not found`, `panicked` or `[ERROR]` lines,
//!   and the log is non-empty. Passes without a bundle (CI without a built
//!   app).
//! - `MUST` kill the spawned process before returning (mechanism:
//!   `Child::kill` + `Child::wait`).
//!
//! ## Limits
//!
//! - `web content process terminated` is logged as a warning, not a failure:
//!   it tracks the known `Static/Application` embedding gap owned by
//!   Maintain/Sky, not the `index.html` asset lookup this smoke guards.
//! - Only checks the first 12 s of stdout/stderr, not the OS log file, and
//!   does not drive the UI.
//! - Replaces the former `Test/FirstLaunch.sh` script, which the repository
//!   ShellAllowlist gate disallows (`Run.sh`/`prepublishOnly.sh` only).

use std::{
	path::PathBuf,
	process::{Command, Stdio},
	thread::sleep,
	time::{Duration, Instant},
};

/// Finds a built Mountain binary, if one exists.
fn Bundle_Binary() -> Option<PathBuf> {
	if let Ok(Path) = std::env::var("MOUNTAIN_APP_BINARY") {
		let Path = PathBuf::from(Path);

		if Path.is_file() {
			return Some(Path);
		}
	}

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Candidates = [
		Root.join(
			"../../Target/debug/bundle/macos/Mountain.app/Contents/MacOS/\
			 Mountain",
		),
		Root.join(
			"Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain",
		),
	];

	Candidates.into_iter().find(|Path| Path.is_file())
}

#[test]
fn First_Launch_Opens_Index() {
	let Some(Binary) = Bundle_Binary() else {
		eprintln!("[FirstLaunch] no built bundle binary; skipped");

		return;
	};

	let Log = std::env::temp_dir()
		.join(format!("mountain-firstlaunch-{}.log", std::process::id()));

	let Out = std::fs::File::create(&Log).expect("launch log");

	let Err_Stream = Out.try_clone().expect("launch log clone");

	let mut Child = Command::new(&Binary)
		.env_remove("LandRoute")
		.env_remove("LandProfile")
		.stdout(Stdio::from(Out))
		.stderr(Stdio::from(Err_Stream))
		.spawn()
		.expect("spawn Mountain binary");

	let Start = Instant::now();

	let mut Exited = false;

	while Start.elapsed() < Duration::from_secs(12) {
		sleep(Duration::from_millis(250));

		if matches!(Child.try_wait(), Ok(Some(_))) {
			Exited = true;

			break;
		}

		let Text = std::fs::read_to_string(&Log).unwrap_or_default();

		if Text.contains("tiny_http") && Start.elapsed() >= Duration::from_secs(3)
		{
			break;
		}
	}

	let Alive = matches!(Child.try_wait(), Ok(None));

	let _ = Child.kill();

	let _ = Child.wait();

	let Text = std::fs::read_to_string(&Log).unwrap_or_default();

	let _ = std::fs::remove_file(&Log);

	assert!(
		!Exited && Alive,
		"Mountain exited before the first-launch check; log:\n{}",
		Text
	);

	for Fatal in ["asset not found", "panicked", "[ERROR]"] {
		assert!(
			!Text.contains(Fatal),
			"first-launch log contains '{}':\n{}",
			Fatal,
			Text
		);
	}

	if Text.contains("web content process terminated") {
		eprintln!(
			"[FirstLaunch] note: web content process terminated (known \
			 Static/Application embedding gap)"
		);
	}

	assert!(!Text.is_empty(), "first-launch log is empty");
}
