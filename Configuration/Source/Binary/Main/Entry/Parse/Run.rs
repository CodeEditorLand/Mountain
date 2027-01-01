//! # LibraryMountain::Binary::Main::Entry::Parse::Run: boot prelude, CLI and route parsing
//!
//! ## Contract
//!
//! - `Fn() -> Option<Outcome::ParseOutcomeRowType>`: runs the pre-runtime boot
//!   prelude, builds the Tokio runtime, splits argv into clap arguments and
//!   deep-link targets, queues targets for readiness-gated delivery, parses the
//!   CLI verb and resolves the Route record.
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
//! - Does not build state, the Tauri app or the event loop. It does not select
//!   the keyring default store (first secret use owns that through
//!   `Environment::Language::SecretProvider::EnsureKeyringStore::Fn`) and does
//!   not run the feature availability summary or the Tauri security drift check
//!   (both are deferred to `RunEvent::Ready` in
//!   `Binary::Main::Entry::Run::Fn`).

/// Resolves and applies the tuned Tokio runtime settings for `ReactorRuntime`.
#[cfg(feature = "ReactorRuntime")]
mod RuntimeConfig;

/// Runs the pre-runtime prelude, builds the runtime and parses CLI and route.
pub fn Fn() -> Option<super::Outcome::ParseOutcomeRowType> {
	// -------------------------------------------------------------------------
	// [Boot] [Environment] Kick off the interactive-shell env probe FIRST so
	// the `$SHELL -ilc env` child runs concurrently with the dev-log sink open
	// below. The merge (`Probe::Finish`) happens further down, still on the
	// single-threaded pre-Tokio boot path where `set_var` is sound and before
	// any Mountain child process spawns.
	// Skip entirely when launched from a TTY (terminal already has the
	// right env). On macOS, `std::io::stdin().is_terminal()` is the
	// canonical check - waits for is-terminal 0.5; in the interim,
	// probe `TERM_PROGRAM` env var which macOS Terminal.app and iTerm2
	// both set. `TERM=xterm-256color` alone is unreliable (pipelines
	// set it too). No-op when skip or the shell probe fails/times out.
	// -------------------------------------------------------------------------
	let IsTTYLaunch = Hosted::Environment::Read::String("TERM_PROGRAM")
		.is_some()
		|| Hosted::Environment::Read::String("TERM")
			.is_some_and(|V| V != "dumb" && V != "unknown");

	let PendingShellEnvironment = if IsTTYLaunch {
		None
	} else {
		crate::Environment::Utility::EnhanceShellEnvironment::Launch::Begin::Fn(
		)
	};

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
	// so the log-init work above already consumed part of the shell's budget.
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
			fn LoadEnvironmentFile(Path: &std::path::Path) -> bool {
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

							if Hosted::Environment::Read::OS(CleanKey).is_none()
							{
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

			let mut Candidates: Vec<std::path::PathBuf> = Vec::new();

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
			Hosted::Environment::Read::String("Profile")
				.unwrap_or_else(|| String::from("unknown")),
			Hosted::Environment::Read::String("Pack")
				.unwrap_or_else(|| String::from("Unknown")),
			Hosted::Environment::Read::String("Bundle").unwrap_or_default(),
			Hosted::Environment::Read::String("Compiler")
				.unwrap_or_else(|| String::from("default"))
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
				WorkerThreads: Config.WorkerThreads,

				MaxBlockingThreads: Config.MaxBlockingThreads,

				ThreadName: RuntimeConfig::THREAD_NAME,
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
	//   only) -> Parse::Run::Fn prelude (shell env probe, dev-log sink, tier
	//   banner, panic hook - none use tauri::async_runtime) -> runtime build ->
	//   `set` here -> block_on (argv split, deep-link queue, clap parse, CLI
	//   dispatch, route resolution) -> Boot::Fn block_on (State::Prepare) ->
	//   Window::Build::Fn (first Tauri builder/plugin). The keyring default
	//   store is selected on first secret use
	//   (`SecretProvider::EnsureKeyringStore::Fn`) and the feature availability
	//   summary plus Tauri security drift check run once on `RunEvent::Ready`
	//   (`Entry::Run::Fn`), so none of them is part of this prelude.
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
		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
			// ---------------------------------------------------------------------
			// [Boot] [Args] Parse the PascalCase verb surface: `CLI::Root` owns
			// the parser and answers `--help` and `--version` itself.
			// ---------------------------------------------------------------------
			// Split raw argv before clap sees it: positional file paths and
			// `scheme://` URIs are deep-link targets, not CLI verbs. The
			// remaining arguments (program name, `Open`, flags and their
			// values) go to the unchanged clap parser.
			let RawArgs: Vec<std::ffi::OsString> =
				std::env::args_os().collect();

			let Split =
				crate::Binary::Host::DeepLink::Parse::Split::Fn(&RawArgs);

			// A positional `.code-workspace` argument opens multi-root
			// workspace mode at boot instead of being delivered later as a text
			// document. Other positional targets keep their existing deep-link
			// routing.
			let mut PositionalWorkspace: Option<std::path::PathBuf> = None;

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

			let Parsed =
				<crate::CLI::Root::CLIRootRow as clap::Parser>::parse_from(
					Split.CLIArgs,
				);

			let Outcome = match crate::CLI::Run::Fn(Parsed.Verb) {
				Ok(Each) => Each,

				Err(Cause) => {
					eprintln!("Error: {}", Cause);

					crate::Binary::Host::SingleInstance::Lock::Release::Fn();

					std::process::exit(1);
				},
			};

			let Launch = match Outcome {
				crate::CLI::Run::Outcome::RunOutcomeEnum::Launch(Launch) => {
					Launch
				},

				crate::CLI::Run::Outcome::RunOutcomeEnum::Extension(
					Extension,
				) => {
					// Headless extension management: publish the profile roots
					// the operation acts on, run the operation, then exit
					// without building the Tauri app, state or window.
					crate::CLI::LaunchOverrides::Set(
						crate::CLI::LaunchOverrides::CLILaunchOverrides {
							UserDataDir:Extension.UserDataDir.clone(),

							ExtensionsDir:Extension.ExtensionsDir.clone(),

							..crate::CLI::LaunchOverrides::CLILaunchOverrides::default()
						},
					);

					let Result =
						crate::ExtensionManagement::CLI::Run::Fn(&Extension)
							.await;

					crate::Binary::Host::SingleInstance::Lock::Release::Fn();

					match Result {
						Ok(()) => std::process::exit(0),

						Err(Cause) => {
							eprintln!("Error: {}", Cause);

							std::process::exit(1);
						},
					}
				},
			};

			// Queue the launch targets parsed from flags after the positional
			// targets the argv split already extracted
			// (goto/diff/merge/command).
			for Goto in &Launch.Goto {
				Targets.push(
					crate::Binary::Host::DeepLink::Parse::Target::Enum::Goto(
						Goto.clone(),
					),
				);
			}

			if !Launch.Diff.is_empty() {
				Targets.push(
					crate::Binary::Host::DeepLink::Parse::Target::Enum::Diff(
						Launch.Diff.clone(),
					),
				);
			}

			if !Launch.Merge.is_empty() {
				Targets.push(
					crate::Binary::Host::DeepLink::Parse::Target::Enum::Merge(
						Launch.Merge.clone(),
					),
				);
			}

			for Command in &Launch.Commands {
				Targets.push(
					crate::Binary::Host::DeepLink::Parse::Target::Enum::Command(
						Command.clone(),
					),
				);
			}

			crate::Binary::Host::SingleInstance::Deliver::Submit::Fn(Targets);

			// Upstream `--wait`: the launch stays alive until its marker file
			// is deleted. A launch that lands in this process (the primary)
			// creates its own marker and the close watcher
			// (`SingleInstance::Wait:: Start_Primary`) exits the process once
			// the marker disappears; a launch forwarded to a running primary
			// already waited in `Boot::Fn` on `Secondary_Wait` before this
			// parse runs.
			if Launch.Wait {
				match crate::Binary::Host::SingleInstance::Wait::Create_Marker()
				{
					Some(Marker) => {
						crate::Binary::Host::SingleInstance::Wait::Start_Primary(&Marker);

						dev_log!(
							"lifecycle",
							"[Boot] [CLI] --Wait marker={} watches the window close",
							Marker.display()
						);
					},

					None => {
						dev_log!(
							"lifecycle",
							"warn: [Boot] [CLI] --Wait marker could not be created; \
							 the launcher does not wait for the window close"
						);
					},
				}
			}

			let WorkSpaceConfigurationPath =
				Launch.Workspace.or(PositionalWorkspace);

			// Publish the parsed launch overrides before state building or
			// Tauri setup resolves any profile/extension/locale path.
			// Environment-only launches leave every field unset and fall back
			// to the existing environment keys in each consumer.
			crate::CLI::LaunchOverrides::Set(
				crate::CLI::LaunchOverrides::CLILaunchOverrides {
					UserDataDir: Launch.UserDataDir,

					ExtensionsDir: Launch.ExtensionsDir,

					ExtensionDevelopmentPath: Launch.ExtensionDevelopmentPath,

					ExtensionDevelopmentKind: Launch.ExtensionDevelopmentKind,

					ExtensionTestsPath: Launch.ExtensionTestsPath,

					Locale: Launch.Locale,

					DisableExtensions: Launch.DisableExtensions,

					DisableExtension: Launch.DisableExtension,

					EnableProposedAPI: Launch.EnableProposedAPI,

					InspectExtensions: Launch.InspectExtensions,

					InspectPtyHost: Launch.InspectPtyHost,

					InspectAgentHost: Launch.InspectAgentHost,

					InspectSharedProcess: Launch.InspectSharedProcess,

					DebugId: Launch.DebugId,

					ExtensionEnvironment: Launch.ExtensionEnvironment,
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

			(Launch.Folder, WorkSpaceConfigurationPath, Route)
		});

	Some(super::Outcome::ParseOutcomeRowType {
		Runtime,
		InitialFolders,
		WorkSpaceConfigurationPath,
		Route,
	})
}

use crate::dev_log;
