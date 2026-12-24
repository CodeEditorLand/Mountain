//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::ForwardIO: forward child IO
//!
//! ## Contract
//!
//! - `Fn(Process)`: forwards the server's stdout/stderr lines to the dev log.
//!
//! ## Limits
//!
//! - Spawns one detached reader task per pipe; takes the pipes from the child.

use crate::dev_log;

/// Forwards the server's stdout/stderr lines to the dev log.
pub(super) fn Fn(Process:&mut tokio::process::Child) {
	use tokio::io::{AsyncBufReadExt, BufReader};

	if let Some(Stdout) = Process.stdout.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stdout).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stdout] {}", Line);
			}
		});
	}

	if let Some(Stderr) = Process.stderr.take() {
		tauri::async_runtime::spawn(async move {
			let mut Lines = BufReader::new(Stderr).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				dev_log!("server", "[Server stderr] {}", Line);
			}
		});
	}
}
