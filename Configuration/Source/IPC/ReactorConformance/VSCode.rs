//! # LibraryMountain::IPC::ReactorConformance::VSCode: VS Code-derived semantic oracle suites
//!
//! ## Contract
//!
//! - `Suites()` builds twelve behavioural suites in fixed order:
//!   `VSCode::FileSystem`, `VSCode::Configuration`, `VSCode::Workspace`,
//!   `VSCode::Storage`, `VSCode::Diagnostics`, `VSCode::WorkingCopy`,
//!   `VSCode::NavigationHistory`, `VSCode::Keybindings`,
//!   `VSCode::OutputChannels`, `VSCode::TerminalState`, `VSCode::Debug` and
//!   `VSCode::ExtensionState`. Every expected value is taken from vendored VS
//!   Code tests or source under
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/**` and cited at the check;
//!   no expected value is copied from Mountain's implementation.
//! - `VSCode::FileSystem` exercises Mountain's public
//!   `VSCode::base::common::uri::URI::{percentDecode, parse, file,
//!   file::ToPath}` helpers against `base/test/common/uri.test.ts`, plus
//!   `ReactorCommands` file-service wires (`file:writeFile`, `file:readFile`,
//!   `file:exists`, `file:delete`, `file:realpath`, `file:mkdir`,
//!   `file:readdir`) against
//!   `platform/files/test/node/diskFileSystemProvider.test.ts` and the
//!   `FileType` contract in `platform/files/common/files.ts`. Windows
//!   path-spelling checks report one `Unsupported` check on other platforms;
//!   the file-service checks report one `Unsupported` check when
//!   `ReactorCommands` is not compiled.
//! - `VSCode::Configuration` exercises the pure configuration-tree helpers in
//!   `Environment::Workspace::ConfigurationProvider::Loading::{Merge, Language,
//!   Paths}` and `ProcessManagement::InitializationData::Configuration` against
//!   `platform/configuration/test/common/configuration.test.ts`,
//!   `configurationModels.test.ts` and
//!   `platform/configuration/common/configurationRegistry.ts`.
//! - `VSCode::Workspace` exercises the closest-containing-folder helper against
//!   `platform/workspace/test/common/workspace.test.ts` `getFolder` cases and,
//!   when `ReactorWorkspaceState` is compiled, the workspace-folder delta
//!   against the `Workspace.update` folder-change cases. Without the feature it
//!   reports one `Unsupported` check.
//! - `VSCode::Storage` exercises the real `ConfigurationState` global and
//!   workspace memento handles against
//!   `platform/storage/test/common/storageService.test.ts` when
//!   `ReactorMementos` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::Diagnostics` exercises the real `DiagnosticsState` owner and
//!   resource marker maps against
//!   `platform/markers/test/common/markerService.test.ts` and the
//!   `MarkerSeverity` wire values in `platform/markers/common/markers.ts` when
//!   `ReactorDiagnostics` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::WorkingCopy` exercises the real `WorkingCopy` dirty set against
//!   `workbench/services/workingCopy/test/common/workingCopyService.test.ts`
//!   and `workbench/services/workingCopy/common/workingCopyService.ts` when
//!   `ReactorDocuments` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::NavigationHistory` exercises the real `NavigationHistoryState`
//!   URI stack and cursor against
//!   `workbench/services/history/test/browser/historyService.test.ts` when
//!   `ReactorNavigation` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::Keybindings` exercises the real `KeybindingState` registry
//!   against `platform/keybinding/common/keybindingsRegistry.ts` and
//!   `platform/keybinding/test/common/keybindingResolver.test.ts` when
//!   `ReactorKeybindings` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::OutputChannels` exercises the real `OutputChannels` table and
//!   `OutputChannelStateDTO` content methods against
//!   `workbench/services/output/common/output.ts`,
//!   `workbench/api/common/extHostOutput.ts` and
//!   `workbench/contrib/output/test/browser/outputServices.test.ts` when
//!   `ReactorOutput` is compiled; otherwise it reports one `Unsupported` check.
//! - `VSCode::TerminalState` exercises the real `TerminalState` registry and
//!   pre-start output buffering against
//!   `workbench/contrib/terminal/test/common/terminalDataBuffering.test.ts`,
//!   `workbench/contrib/terminal/test/browser/terminalInstance.test.ts`,
//!   `workbench/contrib/terminal/test/browser/terminalService.test.ts` and
//!   `workbench/api/test/browser/mainThreadTerminalService.test.ts` when
//!   `ReactorTerminalState` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `VSCode::Debug` exercises the real `DebugState` breakpoint store and
//!   session registry against
//!   `workbench/contrib/debug/test/browser/breakpoints.test.ts`,
//!   `workbench/contrib/debug/test/browser/callStack.test.ts` and
//!   `workbench/contrib/debug/common/debugModel.ts` when `ReactorDebug` is
//!   compiled; otherwise it reports one `Unsupported` check.
//! - `VSCode::ExtensionState` exercises the real `ExtensionRegistry` command
//!   map and enabled-proposed-API map against
//!   `platform/commands/test/common/commands.test.ts` and
//!   `workbench/services/extensions/test/common/extensionsProposedApi.test.ts`
//!   when `ReactorRegistry` is compiled; otherwise it reports one `Unsupported`
//!   check.
//! - `GapSuites()` builds separate gap-inventory suites for VS Code behaviours
//!   that Mountain currently does not implement or that diverge from the
//!   vendored oracle. They use `Verdict::Failed` for an implemented path that
//!   disagrees with VS Code and `Verdict::Gap` for a documented missing
//!   capability. `Suites()` deliberately excludes them so registering
//!   `Suites()` in the report keeps the report's zero-failure, zero-gap
//!   invariant; register `GapSuites()` separately when the gaps should be
//!   visible in the report.
//! - Every check runs in isolation; a panic becomes `Failed` with the panic
//!   message. Filesystem fixtures live in a fresh unique `Runtime::TempDir`
//!   removed when the suite finishes; storage checks use fresh
//!   `ConfigurationState` handles with unique keys. No external network,
//!   sidecar or extension host is used.
//!
//! ## Limits
//!
//! - The oracle is a curated subset of VS Code tests, not an exhaustive port:
//!   only the behaviours that map to Mountain's current public URI,
//!   configuration-helper, workspace-folder, memento, diagnostics, dirty-set,
//!   navigation-history, keybinding-registry, output-channel,
//!   terminal-registry/replay, debug-breakpoint/session and extension-registry
//!   command/proposed-API surfaces are encoded.
//! - `VSCode::FileSystem` URI checks assert the decoded URI payload fields; VS
//!   Code's canonical `toString()` percent-encoding (for example `%3A` for a
//!   Windows drive colon) is not encoded by Mountain's `URI::file::URL`, so
//!   that surface is not asserted here.
//! - The gap suites are diagnostics, not certifications: a `Failed` or `Gap`
//!   check means Mountain does not match the cited VS Code expectation today.
//! - Expected values that are platform-specific follow the vendored test's
//!   `isWindows` branch; the non-Windows branch of those checks reports
//!   `Unsupported` because Land's conformance target is Windows.

pub mod Check;

mod Configuration;

mod Debug;

mod Diagnostics;

mod ExtensionState;

mod FileSystem;

mod Gaps;

mod Keybindings;

mod NavigationHistory;

mod OutputChannels;

mod Storage;

mod TerminalState;

mod WorkingCopy;

mod Workspace;

use Reactor::Conformance::Suite;

/// Builds the twelve VS Code-derived parity suites in fixed report order.
pub fn Suites() -> Vec<Suite> {
	vec![
		FileSystem::Fn(),
		Configuration::Fn(),
		Workspace::Fn(),
		Storage::Fn(),
		Diagnostics::Fn(),
		WorkingCopy::Fn(),
		NavigationHistory::Fn(),
		Keybindings::Fn(),
		OutputChannels::Fn(),
		TerminalState::Fn(),
		Debug::Fn(),
		ExtensionState::Fn(),
	]
}

/// Builds the gap-inventory suites for known VS Code divergences and missing
/// capabilities. These are excluded from `Suites()`.
pub fn GapSuites() -> Vec<Suite> { Gaps::Suites() }
