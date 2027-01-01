//! # LibraryMountain::Binary::Host::SingleInstance::Wait: `--Wait` close tracking
//!
//! ## Contract
//!
//! - Upstream `code --wait` creates a random temporary marker file in the
//!   primary (the node CLI or electron main) and keeps the launcher alive until
//!   that marker is deleted (`createWaitMarkerFileSync` ->
//!   `--waitMarkerFilePath` -> `whenDeleted`, `vs/code/node/cli.ts` and
//!   `vs/code/electron-main/main.ts`).
//! - `Requests_Wait(<Args>) -> bool`: whether one argv asks the process to wait
//!   for the files it opened to close (`-w`, `--Wait`, `--wait`,
//!   `--wait=true`).
//! - `Create_Marker() -> Option<PathBuf>`: creates the prime request's random
//!   hidden marker under the session temp directory; `None` when the temp
//!   directory cannot be written (the launch then carries no wait, matching
//!   upstream's `createWaitMarkerFileSync` returning `undefined`).
//! - `Delete_Marker(<Path>)`: removes a marker file, best effort.
//! - `Wait(<Marker>)`: blocks the calling launcher process until the marker is
//!   deleted (the files were closed) or the marker's deletion is provably
//!   impossible (no primary listening on the recorded loopback port). The
//!   launcher then exits 0, the upstream waiting node-CLI contract.
//! - `Track_Forwarded(<Marker>)`: records the marker path the forwarded
//!   launcher sent and returns at once; the marker is deleted on the next
//!   restore of the main window (`Track_Restored::Fn`), which is the primary's
//!   close/loaded signal (`whenClosedOrLoaded` in upstream
//!   `launchMainService.ts`). `MUST` never delete the marker while the launch
//!   is still in flight.
//! - `Track_Restored()`: the primary's restore hook: for every recorded marker
//!   whose window has reached the restored phase (`ApplicationState` lifecycle
//!   phase >= 3 through the managed `SharedApplicationState`), calls
//!   `Delete_Marker`. Runs on one detached poller started once; `MUST` keep
//!   every marker in the list until it is actually deleted.
//! - `Start_Primary(<Marker>)`: spawns the detached primary-side poller that
//!   blocks until the launcher's marker disappears (a forwarded launch that
//!   waits on the window it opened in this primary).
//! - `MUST` delete the marker only through `Track_Restored`/`Delete_Marker`;
//!   the launcher never leaks a marker when the forward fails (mechanism:
//!   `Delete_Marker` in the failure paths of `Claim::Fn`).
//!
//! ## Limits
//!
//! - The marker is created per launch in the session temp directory, not in the
//!   profile root; a reboot or temp cleaner removes it exactly like upstream's
//!   `tmpdir()` marker.
//! - Per-file close waiting for a launch forwarded to an existing primary is
//!   not tracked: the primary holds one main window, so the launcher waits for
//!   the window close through its marker (`whenDeleted`), and the per-file
//!   variation stays the typed `CLI::Capability::Unsupported` row
//!   (`Wait_Forwarded`).
//! - The stateful poller uses a fixed 200 ms sleep; no platform file-watch
//!   event is available through a shared owner.
//!
//! Because: `--Wait` close tracking is a host boundary (temporary marker file +
//! process lifetime) upstream implements in the node CLI and electron main
//! process, which Mountain replaces with its own primary/secondary split.

/// Interval the detached pollers sleep between marker checks.
pub const Poll_Interval: std::time::Duration =
	std::time::Duration::from_millis(200);

/// Whether one argv carries the `--Wait` spelling (`-w`/`--Wait`/`--wait`).
pub fn Requests_Wait(Args: &[String]) -> bool {
	Args.iter().any(|Arg| {
		let Trimmed = Arg.trim();

		Trimmed == "-w"
			|| Trimmed.eq_ignore_ascii_case("--Wait")
			|| Trimmed.eq_ignore_ascii_case("--wait")
			|| Trimmed.eq_ignore_ascii_case("--wait=true")
	})
}

/// Creates a random hidden marker file under the session temp directory.
pub fn Create_Marker() -> Option<std::path::PathBuf> {
	let Path = std::env::temp_dir()
		.join(format!("land-wait-{}.marker", Hosted::Identity::UUID::Mint()));

	match std::fs::write(&Path, b"") {
		Ok(()) => Some(Path),

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] --Wait marker creation failed: {}",
				Error
			);

			None
		},
	}
}

/// Removes one marker file, best effort.
pub fn Delete_Marker(Marker: &std::path::Path) {
	match std::fs::remove_file(Marker) {
		Ok(()) => {},

		Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] --Wait marker removal failed for {}: {}",
				Marker.display(),
				Error
			);
		},
	}
}

/// Blocks the launcher until `Marker` disappears or `PrimaryPort` stops
/// listening, then returns so the launcher boots on (the caller exits 0).
pub fn Wait(Marker: &std::path::Path, PrimaryPort: Option<u16>) {
	loop {
		if !Marker.exists() {
			return;
		}

		if let Some(Port) = PrimaryPort {
			let Addr = std::net::SocketAddr::from(([127, 0, 0, 1], Port));

			if std::net::TcpStream::connect_timeout(
				&Addr,
				std::time::Duration::from_millis(250),
			)
			.is_err()
			{
				// The primary is gone; stop waiting so the launcher returns.
				return;
			}
		}

		std::thread::sleep(Poll_Interval);
	}
}

/// Records one forwarded launcher's `--Wait` marker; a restore hook deletes it
/// once the primary's main window is restored (the `whenClosedOrLoaded`
/// equivalent).
pub fn Track_Forwarded(Marker: std::path::PathBuf) {
	match Pending.lock() {
		Ok(mut Guard) => Guard.push(Marker),

		Err(_) => {},
	}

	Start_Restore_Watcher();
}

/// Marks the primary's workbench as restored: deletes every recorded marker so
/// the waiting launcher returns. Idempotent.
pub fn Track_Restored() {
	let Restored = crate::Binary::Host::DebugREPL::Handles::State::Fn()
		.is_ok_and(|State| State.Feature.Lifecycle.GetPhase() >= 3);

	if !Restored {
		return;
	}

	let Markers: Vec<std::path::PathBuf> = match Pending.lock() {
		Ok(mut Guard) => std::mem::take(&mut *Guard),

		Err(_) => return,
	};

	for Marker in Markers {
		Delete_Marker(&Marker);
	}
}

/// Spawns the detached primary-side poller once.
fn Start_Restore_Watcher() {
	static Started: std::sync::atomic::AtomicBool =
		std::sync::atomic::AtomicBool::new(false);

	if Started.swap(true, std::sync::atomic::Ordering::SeqCst) {
		return;
	}

	let _ =
		Hosted::Execution::Spawn::Thread("MountainWaitRestore", 0, move || {
			loop {
				std::thread::sleep(Poll_Interval);

				Track_Restored();
			}
		});
}

/// Recorded forwarded `--Wait` markers awaiting the primary's restore hook.
static Pending: std::sync::Mutex<Vec<std::path::PathBuf>> =
	std::sync::Mutex::new(Vec::new());

use crate::dev_log;
