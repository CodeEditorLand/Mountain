//! # LibraryMountain::Test::FirstLaunch::Launch::First_Launch_Opens_Index: First_Launch_Opens_Index

#[test]
fn Fn() {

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
		.env("MountainSingleInstance", "Off")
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

		if std::fs::read_to_string(&Log)
			.unwrap_or_default()
			.contains("tiny_http")

			&& Start.elapsed() >= Duration::from_secs(3)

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

	// R28: one occurrence is `tauri-runtime-wry`'s debug line emitted while
	// installing the default terminate handler at webview build time; the
	// handler reloads the webview if a WebContent process really dies.
	let Terminations = Text.matches("web content process terminated").count();

	assert!(
		Terminations <= 1,

		"web content process terminated logged {} times (expected at most \
		 one benign build-time line):\n{}",
		Terminations,

		Text
	);

	assert!(!Text.is_empty(), "first-launch log is empty");
}

use std::{
	path::PathBuf,
	process::{Command, Stdio},
	thread::sleep,
	time::{Duration, Instant},
};

use crate::Support::Bundle_Binary::Fn as Bundle_Binary;
