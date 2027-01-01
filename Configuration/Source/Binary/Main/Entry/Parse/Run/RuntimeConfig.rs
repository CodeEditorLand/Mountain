//! # LibraryMountain::Binary::Main::Entry::Parse::Run::RuntimeConfig: tuned Tokio runtime settings
//!
//! ## Contract
//!
//! - `Config`: the worker-thread count and blocking-pool cap for Mountain's
//!   Tokio runtime.
//! - `FromEnv`: reads `LAND_RUNTIME_WORKERS` and `LAND_RUNTIME_MAX_BLOCKING`,
//!   falling back to detected CPU parallelism and
//!   `DEFAULT_MAX_BLOCKING_THREADS`.
//! - `Resolve`: pure precedence and clamping rules used by `FromEnv`.
//! - `Apply`: applies a `Config` and the `land-runtime` thread name to a Tokio
//!   multi-thread `Builder`.
//!
//! ## Limits
//!
//! - Does not build the runtime, enable drivers or register the handle with
//!   Tauri; `Parse::Run::Fn` owns that order.
//! - Only compiled with the `ReactorRuntime` feature; the default path keeps
//!   Tokio's stock builder untouched.

/// Upper bound for the worker-thread count (Tokio's historical pool ceiling).
pub const MAX_WORKER_THREADS: usize = 512;

/// Upper bound for the blocking-pool cap (Tokio's stock default cap).
pub const MAX_BLOCKING_THREADS: usize = 512;

/// Blocking-pool cap when `LAND_RUNTIME_MAX_BLOCKING` is unset.
pub const DEFAULT_MAX_BLOCKING_THREADS: usize = 64;

/// Name assigned to every Tokio worker and blocking-pool thread.
pub const THREAD_NAME: &str = "land-runtime";

/// Resolved runtime tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
	/// Number of async worker threads.
	pub WorkerThreads: usize,

	/// Maximum number of blocking-pool threads.
	pub MaxBlockingThreads: usize,
}

/// Resolves runtime tuning from the process environment.
///
/// `LAND_RUNTIME_WORKERS` overrides the worker count (default:
/// `available_parallelism`, at least 1); `LAND_RUNTIME_MAX_BLOCKING` overrides
/// the blocking-pool cap (default: `DEFAULT_MAX_BLOCKING_THREADS`). Both are
/// clamped to `[1, 512]`; an unset, empty or unparsable value falls back to
/// the default.
pub fn FromEnv() -> Configuration {
	let Workers = Hosted::Environment::Read::String("LAND_RUNTIME_WORKERS");

	let MaxBlocking =
		Hosted::Environment::Read::String("LAND_RUNTIME_MAX_BLOCKING");

	Resolve(
		Workers.as_deref(),
		MaxBlocking.as_deref(),
		std::thread::available_parallelism().map(|N| N.get()).unwrap_or(1),
	)
}

/// Pure resolution and clamping used by `FromEnv`.
///
/// Kept free of environment reads so unit tests can exercise precedence and
/// bounds without mutating process-wide state.
pub fn Resolve(
	WorkersEnv: Option<&str>,

	MaxBlockingEnv: Option<&str>,

	AvailableParallelism: usize,
) -> Configuration {
	let WorkerDefault = AvailableParallelism.clamp(1, MAX_WORKER_THREADS);

	Configuration {
		WorkerThreads: ParseOverride(WorkersEnv, MAX_WORKER_THREADS)
			.unwrap_or(WorkerDefault),

		MaxBlockingThreads: ParseOverride(MaxBlockingEnv, MAX_BLOCKING_THREADS)
			.unwrap_or(DEFAULT_MAX_BLOCKING_THREADS),
	}
}

/// Parses one integer override and clamps it to `[1, Max]`.
///
/// Returns `None` for unset, empty or non-numeric input so the caller applies
/// its default. A numeric zero clamps to 1 instead of reaching Tokio's
/// `assert!(val > 0)` panic.
fn ParseOverride(Raw: Option<&str>, Max: usize) -> Option<usize> {
	let Parsed = Raw?.trim().parse::<usize>().ok()?;

	Some(Parsed.clamp(1, Max))
}

/// Applies `Configuration` to a Tokio multi-thread builder.
///
/// Sets the worker count, blocking-pool cap and thread name; the caller still
/// enables the drivers (`enable_all`) and builds the runtime.
pub fn Apply(
	mut Builder: tokio::runtime::Builder,

	Configuration: Configuration,
) -> tokio::runtime::Builder {
	Builder
		.worker_threads(Configuration.WorkerThreads)
		.max_blocking_threads(Configuration.MaxBlockingThreads)
		.thread_name(THREAD_NAME);

	Builder
}

#[cfg(test)]
mod Tests {
	use super::{
		Apply,
		DEFAULT_MAX_BLOCKING_THREADS,
		MAX_BLOCKING_THREADS,
		MAX_WORKER_THREADS,
		Resolve,
		THREAD_NAME,
	};

	#[test]
	fn Defaults_Use_Available_Parallelism_And_Bounded_Blocking_Cap() {
		let Resolved = Resolve(None, None, 8);

		assert_eq!(Resolved.WorkerThreads, 8);

		assert_eq!(Resolved.MaxBlockingThreads, DEFAULT_MAX_BLOCKING_THREADS);

		// The defaults are bounded: at least one thread and never above the
		// cap.
		assert!(DEFAULT_MAX_BLOCKING_THREADS >= 1);

		assert!(DEFAULT_MAX_BLOCKING_THREADS <= MAX_BLOCKING_THREADS);

		assert!(
			Resolved.WorkerThreads >= 1
				&& Resolved.WorkerThreads <= MAX_WORKER_THREADS
		);

		assert!(!THREAD_NAME.is_empty());
	}

	#[test]
	fn Env_Overrides_Replace_Defaults() {
		let Resolved = Resolve(Some("6"), Some("12"), 8);

		assert_eq!(Resolved.WorkerThreads, 6);

		assert_eq!(Resolved.MaxBlockingThreads, 12);
	}

	#[test]
	fn Worker_Count_Clamps_To_Bounds() {
		assert_eq!(Resolve(Some("0"), None, 8).WorkerThreads, 1);

		assert_eq!(
			Resolve(Some("999999"), None, 8).WorkerThreads,
			MAX_WORKER_THREADS
		);

		assert_eq!(Resolve(None, None, 0).WorkerThreads, 1);

		assert_eq!(
			Resolve(None, None, 100_000).WorkerThreads,
			MAX_WORKER_THREADS
		);
	}

	#[test]
	fn Blocking_Cap_Clamps_To_Bounds() {
		assert_eq!(Resolve(None, Some("0"), 8).MaxBlockingThreads, 1);

		assert_eq!(
			Resolve(None, Some("999999"), 8).MaxBlockingThreads,
			MAX_BLOCKING_THREADS
		);
	}

	#[test]
	fn Unset_Empty_Or_Invalid_Overrides_Fall_Back_To_Defaults() {
		for Raw in
			[None, Some(""), Some("   "), Some("abc"), Some("-4"), Some("4.5")]
		{
			let Resolved = Resolve(Raw, Raw, 8);

			assert_eq!(Resolved.WorkerThreads, 8);

			assert_eq!(
				Resolved.MaxBlockingThreads,
				DEFAULT_MAX_BLOCKING_THREADS
			);
		}
	}

	#[test]
	fn Whitespace_And_Plus_Sign_Are_Tolerated() {
		let Resolved = Resolve(Some(" 4 "), Some(" +16 "), 8);

		assert_eq!(Resolved.WorkerThreads, 4);

		assert_eq!(Resolved.MaxBlockingThreads, 16);
	}

	#[test]
	fn Apply_Clamps_Zero_To_One_And_Names_Worker_And_Blocking_Threads() {
		let Resolved = Resolve(Some("0"), Some("0"), 1);

		assert_eq!(Resolved.WorkerThreads, 1);

		assert_eq!(Resolved.MaxBlockingThreads, 1);

		let Built =
			Apply(tokio::runtime::Builder::new_multi_thread(), Resolved)
				.enable_all()
				.build()
				.expect("clamped config must satisfy Tokio's builder asserts");

		assert_eq!(
			Built
				.block_on(async {
					tokio::task::spawn_blocking(|| {
						std::thread::current().name().map(str::to_string)
					})
					.await
					.expect("blocking task")
				})
				.as_deref(),
			Some(THREAD_NAME)
		);

		assert_eq!(
			Built
				.block_on(async {
					tokio::spawn(async {
						std::thread::current().name().map(str::to_string)
					})
					.await
					.expect("worker task")
				})
				.as_deref(),
			Some(THREAD_NAME)
		);
	}
}
