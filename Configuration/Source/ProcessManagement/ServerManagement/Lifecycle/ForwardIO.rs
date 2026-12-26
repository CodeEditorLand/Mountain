//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::ForwardIO: forward child IO
//!
//! ## Contract
//!
//! - `Fn(Process)`: forwards the server's stdout/stderr lines to the dev log.
//!
//! ## Limits
//!
//! - Spawns one detached reader task per pipe; takes the pipes from the child.

/// Forwards the server's stdout/stderr lines to the dev log.
pub(crate) fn Fn(Process:&mut tokio::process::Child) {

	if let Some(Stdout) = Process.stdout.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stdout).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stdout] {}", Line);
			}
		});
	}

	use tokio::io::{AsyncBufReadExt, BufReader};

	if let Some(Stderr) = Process.stderr.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stderr).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stderr] {}", Line);
			}
		});
	}
}

use crate::dev_log;
