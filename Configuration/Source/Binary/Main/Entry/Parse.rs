//! # LibraryMountain::Binary::Main::Entry::Parse: boot prelude, CLI and route parsing
//!
//! ## Contract
//!
//! - `Fn() -> Option<Outcome>`: runs the pre-runtime boot prelude (shell env
//!   probe, keyring store init, eager dev-log sink, `.env.Land` load, tier and
//!   profile banner, panic hook), builds the Tokio runtime, splits argv into
//!   clap arguments and deep-link targets (`DeepLink::Parse::Fn`), queues the
//!   targets for readiness-gated delivery (`SingleInstance::Deliver::Submit`),
//!   parses the CLI verb from the filtered arguments through `CLI::Run` and
//!   resolves the `Route` record.
//! - `MUST` install the panic hook before building the Tokio runtime.
//! - `MUST` hand the filtered `CliArgs` (program name included) to clap and
//!   never the raw argv: positional file paths and `land://` / `fiddee://` /
//!   `vscode://`-style URIs would otherwise fail clap's verb parser. The CLI
//!   surface itself (`CLI::Root`) is unchanged.
//! - Refuses a runtime build failure by logging and returning `None`; CLI query
//!   errors exit `1`, route errors exit `2` (mechanism: `match` + `exit`).
//!
//! ## Limits
//!
//! - Does not build state, the Tauri app or the event loop; `Entry::Fn` passes
//!   the returned `Outcome` to `State`, `Window` and `Run`.
//! - Does not deliver deep-link targets itself: `Deliver::Start` in
//!   `AppLifecycleSetup` waits for the workbench's Restored phase and emits
//!   them; a target queued here is delivered once the renderer is ready.
//!
//! Because: every later boot step assumes the environment, keyring, logging and
//! runtime are ready and the launch verb and route are valid.

use crate::dev_log;

/// The boot values parsed before state and window construction.
pub struct Outcome {
	/// The built Tokio runtime that drives the remaining boot steps.
	pub Runtime:tokio::runtime::Runtime,

	/// Folders the CLI asked the editor to open.
	pub InitialFolders:Vec<std::path::PathBuf>,

	/// The resolved build-organization route record.
	pub Route:crate::Route::Struct,
}

/// Runs the pre-runtime prelude, builds the runtime and parses CLI and route.
pub fn Fn() -> Option<Outcome> {
	// -------------------------------------------------------------------------
	// [Boot] [Environment] Kick off the interactive-shell env probe FIRST so
	// the `$SHELL -ilc env` child runs concurrently with keyring init and the
	// dev-log sink open below. The merge (`Probe::Finish`) happens further
	// down, still on the single-threaded pre-Tokio boot path where
	// `set_var` is sound and before any Mountain child process spawns.
	// Skip entirely when launched from a TTY (terminal already has the
	// right env). On macOS, `std::io::stdin().is_terminal()` is the
	// canonical check - waits for is-terminal 0.5; in the interim,
	// probe `TERM_PROGRAM` env var which macOS Terminal.app and iTerm2
	// both set. `TERM=xterm-256color` alone is unreliable (pipelines
	// set it too). No-op when skip or the shell probe fails/times out.
	// -------------------------------------------------------------------------
	let IsTtyLaunch = std::env::var("TERM_PROGRAM").is_ok()
		|| std::env::var("TERM")
			.map_or(false, |V| V != "dumb" && V != "unknown");

	let PendingShellEnvironment = if IsTtyLaunch {
		None
	} else {
		crate::Environment::Utility::EnhanceShellEnvironment::Begin()
	};

	// Initialize the native keyring store (Keychain on macOS) before any
	// code path that calls `Secret::Provider::Trait`. keyring-core 1.0 requires
	// a default store before `Entry::new()` can create or look up credentials.
	// Omitting this causes "No default store has been set, so cannot search or
	// create entries" on every secrets.get call, which in turn prevents
	// extensions (e.g. Roo Code) from completing their webview initialisation.
	//
	// `Entry::store_status()` performs the one-time platform store selection
	// (`apple-native-keyring-store` on macOS) and reports its result, so this
	// is the supported way to force it at boot.
	match keyring::Entry::store_status() {
		Ok(()) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Keyring] Native store initialized for secret \
				 management"
			)
		},

		Err(E) => {
			dev_log!(
				"lifecycle",
				"warn: [Boot] [Keyring] Failed to initialize native store \
				 ({}); secret operations will fall back to no-op",
				E
			)
		},
	}

	// Open `Mountain.dev.log` up front. Forces `InitFileSink` to create
	// the session log header on disk before any other code can panic, so
	// an early crash still leaves a file with a timestamp + pid + tag
	// context for post-mortem. Environment vars are read from the shell here
	// (the `.env.Land` load below may add MORE keys but never overrides
	// Trace / Record because `set_var` only runs when a
	// key is currently unset). Harmless to call: the inner `OnceLock`
	// gates repeat invocations.
	#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
	crate::IPC::DevLog::InitEager::Fn();

	// -------------------------------------------------------------------------
	// [Boot] [Environment] Join the interactive-shell env probe started at the
	// top of Fn() and merge the user's PATH / NVM_DIR / HOMEBREW_PREFIX /
	// JAVA_HOME / ... before any child process is spawned. macOS GUI
	// launches (Finder, Dock, Spotlight, `open <bundle>.app`) start the
	// app with a minimal env where Homebrew, NVM, and similar are not on
	// PATH; without this step the Cocoon node binary, language servers,
	// and `git` calls from extensions all fall back to system defaults
	// (or fail). The wait is bounded by the deadline set at spawn time,
	// so the keyring/log-init work above already consumed part of the
	// shell's budget.
	// -------------------------------------------------------------------------
	match PendingShellEnvironment {
		Some(Pending) => {
			Pending.Finish();
		},

		None => {},
	}

	// -------------------------------------------------------------------------
	// [Boot] [Environment] Load .env.Land into process env so standalone binary
	// invocations pick up Product*, Tier*, Network* vars without requiring
	// the shell to pre-source the env file. Skip when launched from a TTY
	// (terminal already has the right env).
	// -------------------------------------------------------------------------
	if !IsTtyLaunch {
		{
			fn LoadEnvironmentFile(Path:&std::path::Path) -> bool {
				let Ok(Content) = std::fs::read_to_string(Path) else {
					return false;
				};

				for Line in Content.lines() {
					let Trimmed = Line.trim();

					if Trimmed.is_empty() || Trimmed.starts_with('#') {
						continue;
					}

					match Trimmed.split_once('=') {
						Some((Key, Value)) => {
							let CleanKey = Key.trim();

							let CleanValue = Value
								.trim()
								.trim_matches('"')
								.trim_matches('\'');

							if std::env::var_os(CleanKey).is_none() {
								// SAFETY: set_var is called once per key during
								// bootstrap before any
								// threads read env (Tokio runtime starts later
								// in this function).
								unsafe {
									std::env::set_var(CleanKey, CleanValue)
								};
							}
						},

						_ => {},
					}
				}

				true
			}

			let mut Candidates:Vec<std::path::PathBuf> = Vec::new();

			// Most-likely first: this branch only runs for non-TTY (bundle /
			// Finder / `open`) launches where cwd is `/`, so the cwd-based
			// probes below essentially never hit. The real `.env.Land` sits a
			// fixed number of hops above the executable in both layouts
			// (Element/Mountain/Target/<profile>/<bin> → Land/, and the
			// bundled .app's ancestor dirs), so probing `.env.Land` up the
			// exe ancestry first short-circuits in one or two stat()s instead
			// of walking the full list.
			match std::env::current_exe() {
				Ok(Exe) => {
					for Candidate in Exe.ancestors().skip(1).take(6) {
						Candidates.push(Candidate.join(".env.Land"));
					}
				},

				Err(_) => {},
			}

			match std::env::current_dir() {
				Ok(Cwd) => {
					Candidates.push(Cwd.join(".env.Land"));

					match Cwd.parent() {
						Some(Parent) => {
							Candidates.push(Parent.join(".env.Land"));
						},

						None => {},
					}

					Candidates.push(Cwd.join(".env.Land.Sample"));

					match Cwd.parent() {
						Some(Parent) => {
							Candidates.push(Parent.join(".env.Land.Sample"));
						},

						None => {},
					}
				},

				Err(_) => {},
			}

			// Repository-layout fallback: `.env.Land.Sample` up the exe
			// ancestry (the `.env.Land` siblings were already probed first
			// above).
			match std::env::current_exe() {
				Ok(Exe) => {
					for Candidate in Exe.ancestors().skip(1).take(6) {
						Candidates.push(Candidate.join(".env.Land.Sample"));
					}
				},

				Err(_) => {},
			}

			let mut Loaded = false;

			for Candidate in Candidates {
				// `LoadEnvironmentFile` returns false when the read fails, so
				// the open doubles as the existence probe - no separate
				// `exists()` stat() per candidate.
				if LoadEnvironmentFile(&Candidate) {
					dev_log!(
						"lifecycle",
						"[Boot] [Env] Loaded env from {}",
						Candidate.display()
					);

					Loaded = true;

					break;
				}
			}

			if !Loaded {
				dev_log!(
					"lifecycle",
					"[Boot] [Env] No .env.Land / .env.Land.Sample found - \
					 using defaults"
				);
			}
		}
	}

	// -------------------------------------------------------------------------
	// [Boot] [Tier] Resolved tier banner
	// -------------------------------------------------------------------------
	crate::LandFixTier::LogResolvedTiers();

	// -------------------------------------------------------------------------
	// [Boot] [Profile] Self-report
	//
	// The build may bake `Profile`, `Pack`, `Bundle` and `Compiler` into the
	// binary via `cargo:rustc-env`; runtime env lookups do not survive
	// launching the binary from Finder / another shell. `option_env!` falls
	// back to defaults when the build ran outside that script.
	// -------------------------------------------------------------------------
	{
		dev_log!(
			"lifecycle",
			"[LandFix:Profile] Active profile={} workbench={} bundle={} \
			 compiler={}",
			option_env!("Profile").unwrap_or("unknown"),
			option_env!("Pack").unwrap_or("Unknown"),
			option_env!("Bundle").unwrap_or(""),
			option_env!("Compiler").unwrap_or("default")
		);
	}

	// -------------------------------------------------------------------------
	// [Boot] [Panic] Install the panic hook before the runtime exists so a
	// panic during runtime build or boot lands in stderr and Mountain.dev.log.
	// -------------------------------------------------------------------------
	crate::Binary::Initialize::PanicHook::Install();

	// -------------------------------------------------------------------------
	// [Boot] [Runtime] Tokio runtime creation
	// -------------------------------------------------------------------------
	TraceStep!("[Boot] [Runtime] Building Tokio runtime...");

	TraceStep!("[Boot] [Runtime] Tokio runtime built.");

	let Runtime = match tokio::runtime::Builder::new_multi_thread()
		.enable_all()
		.build()
	{
		Ok(Runtime) => Runtime,

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] [Runtime] Failed to build Tokio runtime: {}",
				Error
			);

			return None;
		},
	};

	let (InitialFolders, Route) = Runtime.block_on(async {
		// ---------------------------------------------------------------------
		// [Boot] [Args] Parse the PascalCase verb surface: `CLI::Root` owns
		// the parser and answers `--help` and `--version` itself.
		// ---------------------------------------------------------------------
		// Split raw argv before clap sees it: positional file paths and
		// `scheme://` URIs are deep-link targets, not CLI verbs. The remaining
		// arguments (program name, `Open`, flags and their values) go to the
		// unchanged clap parser.
		let RawArgs:Vec<std::ffi::OsString> = std::env::args_os().collect();

		let Split = crate::Binary::DeepLink::Parse::Fn(&RawArgs);

		crate::Binary::SingleInstance::Deliver::Submit(Split.Targets);

		let Parsed = <crate::CLI::Root::Struct as clap::Parser>::parse_from(
			Split.CliArgs,
		);

		let (_InitialFolders, _WorkSpaceConfigurationPath) =
			match match crate::CLI::Run::Fn(Parsed.Verb) {
				Ok(Each) => Each,

				Err(Cause) => {
					eprintln!("Error: {}", Cause);

					crate::Binary::SingleInstance::Lock::Release();

					std::process::exit(1);
				},
			} {
				crate::CLI::Run::Outcome::Enum::Launch {
					Folder,
					Workspace,
				} => (Folder, Workspace),
			};

		// ---------------------------------------------------------------------
		// [Boot] [Route] Resolve the build-organization route record. An
		// invalid combination is refused naming the field before any service
		// starts.
		// ---------------------------------------------------------------------
		let Route = match crate::Route::Resolve() {
			Ok(Route) => Route,

			Err(Cause) => {
				dev_log!("lifecycle", "error: [Boot] [Route] {}", Cause);

				eprintln!("{}", Cause);

				crate::Binary::SingleInstance::Lock::Release();

				std::process::exit(2);
			},
		};

		dev_log!(
			"lifecycle",
			"[Boot] [Route] {}",
			crate::Route::Describe(&Route)
		);

		dev_log!(
			"lifecycle",
			"[Boot] [Route] path={}",
			crate::Route::Runtime_Path(&Route)
		);

		(_InitialFolders, Route)
	});

	Some(Outcome { Runtime, InitialFolders, Route })
}
