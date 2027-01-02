//! # LibraryMountain::IPC::ReactorConformance::VSCode::TerminalState: VS Code terminal-registry and pre-start replay oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::TerminalState`.
//! - With `ReactorTerminalState`, exercises the real `TerminalState` registry
//!   (`AddOrUpdate`, `Get`, `GetAll`, `Count`, `Contains`, `Remove`, `Clear`,
//!   `UpdateTitle`, `AppendOutput`, `Start`) against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/terminal/
//!   test/common/terminalDataBuffering.test.ts` (per-terminal ordered batching
//!   and flush, cited per check),
//!   `workbench/contrib/terminal/test/browser/terminalInstance.test.ts`
//!   (`rename` sets the terminal title) and
//!   `workbench/api/test/browser/mainThreadTerminalService.test.ts` (closing
//!   one terminal preserves a live sibling; a closed terminal leaves no
//!   registered instances).
//! - Without `ReactorTerminalState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `TerminalDataBufferer` batches data on a microtask for a live
//!   terminal instance; Mountain buffers PTY output before `localPty:start` and
//!   replays it once at start. The checks map the same observable contract -
//!   chunks are delivered in order, per terminal, once - onto Mountain's
//!   pre-start buffer and `Start` handoff.
//! - With `ReactorTerminal` also compiled, the replay shard owns pending output
//!   and the registry's `StartOutcome.Replay` is empty by contract. The replay
//!   checks therefore assert the exact replayed bytes only when
//!   `ReactorTerminal` is not compiled, and assert the empty registry replay
//!   otherwise; the started-bit and live-emit assertions run in both modes.
//! - VS Code's terminal instance owns xterm, shell integration, process titles,
//!   icon/color metadata and the process manager. Mountain's registry stores
//!   the DTO fields (title, cwd, shell type, handles) and does not spawn or
//!   observe a PTY in this suite; no process, PTY or sidecar is created.
//! - Each check uses a fresh `TerminalState::default()` and synthetic ids. No
//!   auto-reply rules or revived-id mappings are exercised.

/// Builds the `VSCode::TerminalState` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::TerminalState";

	#[cfg(feature = "ReactorTerminalState")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
				State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};
		use super::Check::Fn as Verify;

		let Replay = "VSCode::TerminalState::Replay";

		let Registry = "VSCode::TerminalState::Registry";

		let mut Checks: Vec<Check> = Vec::new();

		let Terminal = |Identifier: u64, Name: &str| -> TerminalStateDTO {
			TerminalStateDTO::Create(
				Identifier,
				Name.to_string(),
				&json!({}),
				"pwsh".to_string(),
			)
			.expect("create terminal state DTO")
		};

		// Oracle: terminalDataBuffering.test.ts:35-55 (`start`: chunks `1`,
		// `2`, `3` fired before the buffer flushes arrive together in order as
		// `123`; data fired after the flush is delivered separately as `4`).
		// Mountain's equivalent handoff is the pre-start pending buffer: chunks
		// before `Start` report buffered (`Some(false)`), `Start` replays them
		// in order exactly once, and chunks after `Start` report live
		// (`Some(true)`).
		Checks.push(Verify(
			"pre-start-output-buffers-until-start",
			Replay,
			Family,
			|| {
				let State = TerminalState::default();

				Run(async {
					let mut Entry = Terminal(8, "pwsh");

					Entry.OSProcessIdentifier = Some(99);

					State.AddOrUpdate(8, Entry).await;

					assert_eq!(State.AppendOutput(8, b"1").await, Some(false));

					assert_eq!(State.AppendOutput(8, b"2").await, Some(false));

					assert_eq!(State.AppendOutput(8, b"3").await, Some(false));

					assert!(!State.Get(8).expect("terminal").PTYStarted);

					let Outcome = State.Start(8).await.expect("start outcome");

					assert_eq!(Outcome.Name, "pwsh");

					assert_eq!(Outcome.PID, 99);

					#[cfg(not(feature = "ReactorTerminal"))]
					assert_eq!(Outcome.Replay, b"123".to_vec());

					#[cfg(feature = "ReactorTerminal")]
					assert!(Outcome.Replay.is_empty());

					assert!(State.Get(8).expect("terminal").PTYStarted);

					// The buffered bytes are consumed by the first start; a
					// second start has nothing left to replay.
					let Again =
						State.Start(8).await.expect("second start outcome");

					assert!(Again.Replay.is_empty());

					assert_eq!(State.AppendOutput(8, b"4").await, Some(true));

					#[cfg(not(feature = "ReactorTerminal"))]
					{
						let Stored = State.Get(8).expect("terminal");

						assert!(Stored.PendingOutput.is_empty());

						assert!(Stored.PTYStarted);
					}
				});
			},
		));

		// Oracle: terminalDataBuffering.test.ts:57-83 (`start 2`: terminals 1
		// and 2 receive interleaved chunks `1,4,2,5,3,6,7`; terminal 1 flushes
		// `123` and terminal 2 flushes `4567`, so buffers never cross between
		// terminals).
		Checks.push(Verify(
			"pending-output-isolated-per-terminal",
			Replay,
			Family,
			|| {
				let State = TerminalState::default();

				Run(async {
					State.AddOrUpdate(1, Terminal(1, "first")).await;

					State.AddOrUpdate(2, Terminal(2, "second")).await;

					assert_eq!(State.AppendOutput(1, b"1").await, Some(false));

					assert_eq!(State.AppendOutput(2, b"4").await, Some(false));

					assert_eq!(State.AppendOutput(1, b"2").await, Some(false));

					assert_eq!(State.AppendOutput(2, b"5").await, Some(false));

					assert_eq!(State.AppendOutput(1, b"3").await, Some(false));

					assert_eq!(State.AppendOutput(2, b"6").await, Some(false));

					assert_eq!(State.AppendOutput(2, b"7").await, Some(false));

					let First = State.Start(1).await.expect("first start");

					let Second = State.Start(2).await.expect("second start");

					assert_eq!(First.Name, "first");

					assert_eq!(Second.Name, "second");

					#[cfg(not(feature = "ReactorTerminal"))]
					{
						assert_eq!(First.Replay, b"123".to_vec());

						assert_eq!(Second.Replay, b"4567".to_vec());
					}

					#[cfg(feature = "ReactorTerminal")]
					{
						assert!(First.Replay.is_empty());

						assert!(Second.Replay.is_empty());
					}
				});
			},
		));

		// Oracle: terminalInstance.test.ts:508-525 (`rename('Test Task Name')`
		// sets `title` to `'Test Task Name'`, and an API-set title is preserved
		// rather than replaced by a process name) and terminalService.test.ts:
		// 272-283 (a title update reaches the terminal's persistent metadata
		// with `lastTitle === 'terminal title'`).
		Checks.push(Verify(
			"title-update-is-stored-on-the-terminal",
			Registry,
			Family,
			|| {
				let State = TerminalState::default();

				Run(async {
					State.AddOrUpdate(3, Terminal(3, "Process")).await;

					assert!(
						State
							.UpdateTitle(3, "Test Task Name".to_string())
							.await
					);

					let Stored = State.Get(3).expect("terminal");

					assert_eq!(Stored.Title, "Test Task Name");

					// The dynamic title overrides the display name without
					// rewriting the terminal's configured name.
					assert_eq!(Stored.Name, "Process");

					// An absent id is refused and nothing is created.
					assert!(
						!State.UpdateTitle(404, "absent".to_string()).await
					);

					assert!(State.Get(404).is_none());
				});
			},
		));

		// Oracle: mainThreadTerminalService.test.ts:272-287 (`closing one API
		// terminal preserves a live terminal`: disposing `closed-terminal`
		// twice is harmless and only that instance is disposed, while
		// `live-terminal` keeps delivering input).
		Checks.push(Verify(
			"remove-one-terminal-preserves-live-sibling",
			Registry,
			Family,
			|| {
				let State = TerminalState::default();

				Run(async {
					State.AddOrUpdate(10, Terminal(10, "Closed")).await;

					State.AddOrUpdate(11, Terminal(11, "Live")).await;

					let Removed =
						State.Remove(10).await.expect("removed terminal");

					assert_eq!(Removed.Identifier, 10);

					assert_eq!(Removed.Name, "Closed");

					assert!(State.Get(10).is_none());

					// Closing the same terminal a second time is a harmless
					// no-op.
					assert!(State.Remove(10).await.is_none());

					assert!(State.Contains(11));

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State.Get(11).expect("live terminal").Name,
						"Live"
					);
				});
			},
		));

		// Oracle: mainThreadTerminalService.test.ts:289-295 (a closed terminal
		// leaves no registered instance behind: `terminals.instances.length`
		// is 0 once the terminal is disposed).
		Checks.push(Verify(
			"clear-removes-every-active-terminal",
			Registry,
			Family,
			|| {
				let State = TerminalState::default();

				Run(async {
					State.AddOrUpdate(20, Terminal(20, "One")).await;

					State.AddOrUpdate(21, Terminal(21, "Two")).await;

					assert_eq!(State.Count(), 2);

					State.Clear().await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(State.Get(20).is_none());

					assert!(!State.Contains(21));
				});
			},
		));

		Suite::new("VSCode::TerminalState", Family, Checks)
	}

	#[cfg(not(feature = "ReactorTerminalState"))]
	{
		Suite::new(
			"VSCode::TerminalState",
			Family,
			vec![Check::Unsupported(
				"VSCode::TerminalState::Registry/feature-off",
				"VSCode::TerminalState::Registry",
				Family,
				"ReactorTerminalState not compiled: no terminal registry reactor is available to exercise",
			)],
		)
	}
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
