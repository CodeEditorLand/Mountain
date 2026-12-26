//! # LibraryMountain::IPC::ReactorConformance::Runtime: shared conformance runtime and temp fixtures
//!
//! ## Contract
//!
//! - `Run(future)` drives `future` on one process-wide, long-lived multi-thread
//!   Tokio runtime shared by every conformance suite, so the lazy process-wide
//!   `ReactorCommands` proactor stays alive for the whole test binary instead
//!   of dying with a per-test runtime.
//! - `TempDir::Fn(tag)` creates a fresh unique temporary directory tagged with
//!   `tag` under the platform temp directory, independent of the current
//!   working directory. Dropping the guard removes the directory tree.
//!
//! ## Limits
//!
//! - `Run` blocks the calling thread and must not be called from inside another
//!   Tokio runtime.
//! - Temporary directories are best-effort cleaned up on drop; a process that
//!   is killed before unwinding can leave one behind.

use std::{
	path::{Path, PathBuf},
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

/// Runs `Future` on the shared long-lived Tokio runtime.
pub fn Run<F:std::future::Future>(Future:F) -> F::Output {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	let Shared = RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("build shared ReactorConformance runtime")
	});

	Shared.block_on(Future)
}

/// A unique temporary directory removed when the guard drops.
#[derive(Debug)]
pub struct TempDir {

	/// Absolute path of the created directory.
	path:PathBuf,
}

impl TempDir {

	/// Creates a fresh unique temporary directory tagged with `Tag`.
	pub fn Fn(Tag:&str) -> Self {
		static NEXT:AtomicU64 = AtomicU64::new(0);

		let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

		let Dir = std::env::temp_dir().join(format!(
			"land-reactor-conformance-{}-{}-{}",

			std::process::id(),

			Tag,

			Unique
		));

		std::fs::create_dir_all(&Dir)
			.expect("create conformance temp directory");

		Self { path:Dir }
	}

	/// Absolute path of the temporary directory.
	pub fn path(&self) -> &Path { &self.path }

	/// Path of `Name` inside the temporary directory.
	pub fn join(&self, Name:&str) -> PathBuf { self.path.join(Name) }

	/// Lossy string form of the temporary directory's path.
	pub fn text(&self) -> String { self.path.to_string_lossy().into_owned() }

	/// Lossy string form of `Name` inside the temporary directory.
	pub fn join_text(&self, Name:&str) -> String {
		self.join(Name).to_string_lossy().into_owned()
	}
}

impl Drop for TempDir {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.path); }
}
