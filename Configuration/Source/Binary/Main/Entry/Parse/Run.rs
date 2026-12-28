//! # LibraryMountain::Binary::Main::Entry::Parse::Run: boot prelude, CLI and route parsing
//!
//! ## Contract
//!
//! - `Fn() -> Option<Outcome::Struct>`: runs the pre-runtime boot prelude,
//!   builds the Tokio runtime, splits argv into clap arguments and deep-link
//!   targets, queues targets for readiness-gated delivery, parses the CLI verb
//!   and resolves the Route record.
//! - Under `ReactorRuntime`, `MUST` tune the runtime through `RuntimeConfig`
//!   and build it through `Hosted::Execution::Runtime::Build`; the handle
//!   registered with `tauri::async_runtime::set` comes from
//!   `Hosted::Execution::Runtime::Tauri_Handle_Of` immediately after the build
//!   and before any Tauri builder, plugin or async-runtime use. Without the
//!   feature the runtime is built through the same owner with
//!   `Hosted::Execution::Topology::Tokio::Stock()`, preserving the stock shape.
//!
//! ## Limits
//!
//! - Does not build state, the Tauri app or the event loop.

/// Resolves and applies the tuned Tokio runtime settings for `ReactorRuntime`.
#[cfg(feature = "ReactorRuntime")]
mod RuntimeConfig;

/// Runs the pre-runtime prelude, builds the runtime and parses CLI and route.
pub fn Fn() -> Option<super::Outcome::Struct> {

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
	let IsTTYLaunch = std::env::var("TERM_PROGRAM").is_ok()

		|| std::env::var("TERM")
			.map_or(false, |V| V != "dumb" && V != "unknown");

	let PendingShellEnvironment = if IsTTYLaunch {
		None
	} else {
		crate::Environment::Utility::EnhanceShellEnvironment::Launch::Begin::Fn(
		)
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
	crate::IPC::DevLog::Sink::InitEager::Fn();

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
	if !IsTTYLaunch {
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
				Ok(CWD) => {
					Candidates.push(CWD.join(".env.Land"));

					match CWD.parent() {
						Some(Parent) => {
							Candidates.push(Parent.join(".env.Land"));
						},

						None => {},
					}

					Candidates.push(CWD.join(".env.Land.Sample"));

					match CWD.parent() {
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
	// [Boot] [Feature] Runtime feature availability summary and warnings
	//
	// Reads the generated FeatureCore manifest and compiled gates: logs one
	// summary line plus one warning per degraded/unavailable feature, and
	// emits the `mountain:feature:availability` OTel event (Telemetry builds).
	// Observation only: never changes feature selection or dispatch.
	// -------------------------------------------------------------------------
	crate::FeatureAvailability::Summary::Fn();

	// -------------------------------------------------------------------------
	// [Boot] [Profile] Self-report
	//
	// Diagnostic only: `Profile`, `Pack`, `Bundle` and `Compiler` are NOT baked
	// into the binary (`Configuration/Build.rs` leaves them out of the
	// `cargo:rustc-env` list so builds differing only in those keys share one
	// Mountain artifact). Read the runtime environment the launcher passed,
	// with the same defaults as before when it did not pass them.
	// -------------------------------------------------------------------------
	{
		dev_log!(
			"lifecycle",

			"[LandFix:Profile] Active profile={} workbench={} bundle={} \
			 compiler={}",
			std::env::var("Profile")
				.unwrap_or_else(|_| String::from("unknown")),

			std::env::var("Pack").unwrap_or_else(|_| String::from("Unknown")),

			std::env::var("Bundle").unwrap_or_default(),

			std::env::var("Compiler")
				.unwrap_or_else(|_| String::from("default"))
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

	// Default path: stock Tokio shape through the one execution owner.
	#[cfg(not(feature = "ReactorRuntime"))]
	let Runtime = match Hosted::Execution::Runtime::Build(
		Hosted::Execution::Topology::Tokio::Stock(),
	) {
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

	// ReactorRuntime path: explicitly tuned multi-thread runtime.
	#[cfg(feature = "ReactorRuntime")]
	let Runtime = {
		let Config = RuntimeConfig::FromEnv();

		dev_log!(
			"lifecycle",

			"[Boot] [Runtime] ReactorRuntime tuning: workers={} \
			 max_blocking={} thread_name={}",
			Config.WorkerThreads,

			Config.MaxBlockingThreads,

			RuntimeConfig::THREAD_NAME
		);

		match Hosted::Execution::Runtime::Build(
			Hosted::Execution::Topology::Tokio {
				WorkerThreads:Config.WorkerThreads,

				MaxBlockingThreads:Config.MaxBlockingThreads,

				ThreadName:RuntimeConfig::THREAD_NAME,
			},
		) {
			Ok(Runtime) => Runtime,

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"error: [Boot] [Runtime] Failed to build Tokio runtime: {}",

					Error
				);

				return None;
			},
		}
	};

	// -------------------------------------------------------------------------
	// [Boot] [Runtime] ReactorRuntime: register Mountain's runtime with Tauri
	//
	// ORDERING INVARIANT: this block MUST stay after the runtime above is
	// built and BEFORE the first `tauri::async_runtime::handle` / `spawn` /
	// `spawn_blocking` / `block_on` call or any `tauri::Builder` / plugin
	// construction. Tauri keeps its global runtime in a `OnceLock`: the first
	// async-runtime access lazily builds a second multi-thread Tokio runtime
	// (`tauri::async_runtime::default_runtime`), while `set` only stores our
	// handle. `set` panics when the slot is already filled, so an earlier
	// Tauri runtime user fails loudly at boot instead of silently leaving two
	// worker pools.
	//
	// Verified order on the current boot path:
	//   Boot::Fn -> SingleInstance::Startup::Claim::Fn (std sockets/threads
	//   only) -> Parse::Run::Fn prelude (shell env probe, keyring, dev-log
	//   sink, tier banner, panic hook - none use tauri::async_runtime) ->
	//   runtime build -> `set` here -> block_on (argv split, deep-link queue,
	//   clap parse, CLI dispatch, route resolution) -> Boot::Fn block_on
	//   (State::Prepare) -> Window::Build::Fn (first Tauri builder/plugin).
	//
	// `set` only stores a handle clone; it spawns no task and creates no
	// runtime, so CLI-only exits that never reach Window::Build (`--help`,
	// `--version`, `help` via clap) pay nothing beyond the runtime they
	// already built. Mountain's `Runtime` stays owned by `Boot::Fn` for the
	// whole `block_on` (which runs the Tauri event loop) and is not dropped
	// while Tauri tasks can still use the handle.
	// -------------------------------------------------------------------------
	#[cfg(feature = "ReactorRuntime")]
	{
		tauri::async_runtime::set(Hosted::Execution::Runtime::Tauri_Handle_Of(
			&Runtime,
		));

		dev_log!(
			"lifecycle",

			"[Boot] [Runtime] ReactorRuntime: registered Mountain's Tokio \
			 handle with Tauri"
		);
	}

	let (InitialFolders, WorkSpaceConfigurationPath, Route) =
		Runtime.block_on(async {
			// ---------------------------------------------------------------------
			// [Boot] [Args] Parse the PascalCase verb surface: `CLI::Root` owns
			// the parser and answers `--help` and `--version` itself.
			// ---------------------------------------------------------------------
			// Split raw argv before clap sees it: positional file paths and
			// `scheme://` URIs are deep-link targets, not CLI verbs. The
			// remaining arguments (program name, `Open`, flags and their
			// values) go to the unchanged clap parser.
			let RawArgs:Vec<std::ffi::OsString> = std::env::args_os().collect();

			let Split =
				crate::Binary::Host::DeepLink::Parse::Split::Fn(&RawArgs);

			// A positional `.code-workspace` argument opens multi-root
			// workspace mode at boot instead of being delivered later as a text
			// document. Other positional targets keep their existing deep-link
			// routing.
			let mut PositionalWorkspace:Option<std::path::PathBuf> = None;

			let mut Targets = Split.Targets;

			Targets.retain(|Target| {
				if let crate::Binary::Host::DeepLink::Parse::Target::Enum::Path(
				Path,
			) = Target
			{
				if PositionalWorkspace.is_none()

					&& crate::Binary::Initialize::CLIParse::IsWorkspaceFile::Fn(
						Path,
					)

				{
					PositionalWorkspace = Some(Path.clone());

					return false;
				}
			}

				true
			});

			crate::Binary::Host::SingleInstance::Deliver::Submit::Fn(Targets);

			let Parsed = <crate::CLI::Root::Struct as clap::Parser>::parse_from(
				Split.CLIArgs,
			);

			let (
				InitialFolders,

				WorkSpaceConfigurationPath,

				UserDataDir,

				ExtensionsDir,

				ExtensionDevelopmentPath,

				Locale,

				DisableExtensions,
			) = match match crate::CLI::Run::Fn(Parsed.Verb) {
				Ok(Each) => Each,

				Err(Cause) => {
					eprintln!("Error: {}", Cause);

					crate::Binary::Host::SingleInstance::Lock::Release::Fn();

					std::process::exit(1);
				},
			} {
				crate::CLI::Run::Outcome::Enum::Launch {
					Folder,
					Workspace,
					UserDataDir,
					ExtensionsDir,
					ExtensionDevelopmentPath,
					Locale,
					DisableExtensions,
				} => {
					(
						Folder,

						Workspace,

						UserDataDir,

						ExtensionsDir,

						ExtensionDevelopmentPath,

						Locale,

						DisableExtensions,
					)
				},
			};

			let WorkSpaceConfigurationPath =
				WorkSpaceConfigurationPath.or(PositionalWorkspace);

			// Publish the parsed launch overrides before state building or
			// Tauri setup resolves any profile/extension/locale path.
			// Environment-only launches leave every field unset and fall back
			// to the existing environment keys in each consumer.
			crate::CLI::LaunchOverrides::Set(
				crate::CLI::LaunchOverrides::Struct {
					UserDataDir,
					ExtensionsDir,
					ExtensionDevelopmentPath,
					Locale,
					DisableExtensions,
				},
			);

			// ---------------------------------------------------------------------
			// [Boot] [Route] Resolve the build-organization route record. An
			// invalid combination is refused naming the field before any
			// service starts.
			// ---------------------------------------------------------------------
			let Route = match crate::Route::Resolution::Resolve::Fn() {
				Ok(Route) => Route,

				Err(Cause) => {
					dev_log!("lifecycle", "error: [Boot] [Route] {}", Cause);

					eprintln!("{}", Cause);

					crate::Binary::Host::SingleInstance::Lock::Release::Fn();

					std::process::exit(2);
				},
			};

			// Publish the boot route so the unified core's runtime branch
			// predicates read the same record the build-organization route
			// uses.
			crate::Route::Resolution::Active::Set(&Route);

			dev_log!(
				"lifecycle",

				"[Boot] [Route] {}",

				crate::Route::Describe::Fn(&Route)
			);

			dev_log!(
				"lifecycle",

				"[Boot] [Route] path={}",

				crate::Route::Branch::Path::Runtime_Path::Fn(&Route)
			);

			(InitialFolders, WorkSpaceConfigurationPath, Route)
		});

	Some(super::Outcome::Struct {
		Runtime,
		InitialFolders,
		WorkSpaceConfigurationPath,
		Route,
	})
}

use crate::dev_log;
