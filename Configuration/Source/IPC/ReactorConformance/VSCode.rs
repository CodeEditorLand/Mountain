//! # LibraryMountain::IPC::ReactorConformance::VSCode: VS Code-derived semantic oracle suites
//!
//! ## Contract
//!
//! - `Suites()` builds twenty-five behavioural suites in fixed order:
//!   `VSCode::FileSystem`, `VSCode::Configuration`, `VSCode::Workspace`,
//!   `VSCode::Storage`, `VSCode::Diagnostics`, `VSCode::WorkingCopy`,
//!   `VSCode::NavigationHistory`, `VSCode::Keybindings`,
//!   `VSCode::OutputChannels`, `VSCode::TerminalState`, `VSCode::Debug` and
//!   `VSCode::ExtensionState`, followed by `VSCode::Tasks`,
//!   `VSCode::Documents`, `VSCode::ScannedExtensions` and
//!   `VSCode::ProviderRegistration`, followed by `VSCode::TreeViews` and
//!   `VSCode::Webviews`, followed by `VSCode::Decorations`,
//!   `VSCode::LifecyclePhases`, `VSCode::WhenClauses`,
//!   `VSCode::WorkspaceFolders` and `VSCode::WorkspaceTrust`, followed by
//!   `VSCode::LanguageDetection` and `VSCode::TextPositions`. Every expected
//!   value is taken from vendored VS Code tests or source under
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/**` and cited at the check;
//!   no expected value is copied from Mountain's implementation.
//! - `VSCode::FileSystem` exercises Mountain's public
//!   `VSCode::base::common::uri::URI::{percentDecode, parse, file,
//!   file::ToPath, toString, fsPath, revive}` helpers against
//!   `base/test/common/uri.test.ts` and `base/common/uri.ts`, plus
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
//!   `OutputChannelStateDTO` content methods (append, replace, clear) plus
//!   insert-only-when-absent registration against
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
//! - `VSCode::Tasks` exercises the real `Tasks` provider registry, execution
//!   records, resolved-task definitions and remembered task signatures against
//!   `workbench/api/browser/mainThreadTask.ts`,
//!   `workbench/api/common/extHostTask.ts`,
//!   `workbench/api/common/shared/tasks.ts` and
//!   `workbench/contrib/tasks/common/tasks.ts` when `ReactorTasks` is compiled;
//!   otherwise it reports one `Unsupported` check.
//! - `VSCode::Documents` exercises the real `Documents` open-document registry
//!   and `DocumentStateDTO` text-model methods (including upstream
//!   majority-EOL mixed-ending normalisation) against
//!   `workbench/api/common/extHostDocumentsAndEditors.ts`,
//!   `workbench/api/common/extHostDocumentData.ts`,
//!   `workbench/api/test/browser/extHostDocumentsAndEditors.test.ts`,
//!   `workbench/api/test/browser/extHostDocumentData.test.ts`,
//!   `editor/test/common/model/textModel.test.ts`,
//!   `editor/test/common/model/editableTextModel.test.ts` and
//!   `editor/common/model/textModel.ts` when `ReactorDocuments` is compiled;
//!   otherwise it reports one `Unsupported` check.
//! - `VSCode::ScannedExtensions` exercises the real `ScannedExtensions`
//!   extension-description registry against
//!   `workbench/services/extensions/common/extensionDescriptionRegistry.ts` and
//!   `workbench/services/extensions/test/common/extensionDescriptionRegistry.
//!   test.ts` when `ReactorExtensionState` is compiled; otherwise it reports
//!   one `Unsupported` check.
//! - `VSCode::ProviderRegistration` exercises the real `ProviderRegistration`
//!   language-provider table and `ProviderRegistrationDTO::MatchesSelector`
//!   against `workbench/api/browser/mainThreadLanguageFeatures.ts`,
//!   `editor/common/languageFeatureRegistry.ts`,
//!   `workbench/api/test/browser/extHostLanguageFeatures.test.ts` and
//!   `editor/test/common/modes/languageSelector.test.ts` when
//!   `ReactorExtensionState` is compiled; otherwise it reports one
//!   `Unsupported` check.
//! - `VSCode::TreeViews` exercises the real `TreeViews` reactor-backed registry
//!   and `TreeViewStateDTO` view row (view-level fields plus per-item
//!   expansion, ordered selection and checkbox state) against
//!   `workbench/api/common/extHostTreeViews.ts`,
//!   `workbench/api/browser/mainThreadTreeViews.ts` and
//!   `workbench/api/test/browser/extHostTreeViews.test.ts` when
//!   `ReactorSurfaceState` is compiled; otherwise it reports one `Unsupported`
//!   check. Registration, keyed replacement, removal, clearing, visibility and
//!   the title/description/message/badge presentation fields are covered.
//! - `VSCode::Webviews` exercises the real `WebviewState` reactor tables and
//!   `WebviewStateDTO` panel row against
//!   `workbench/api/common/extHostWebviewPanels.ts`,
//!   `workbench/api/common/extHostWebview.ts`,
//!   `workbench/api/browser/mainThreadWebviewPanels.ts`,
//!   `workbench/api/common/extHostWebviewView.ts`,
//!   `workbench/api/browser/mainThreadWebviewViews.ts`,
//!   `workbench/api/browser/mainThreadWebviews.ts`,
//!   `workbench/contrib/webview/browser/webviewElement.ts`,
//!   `workbench/api/test/browser/extHostWebview.test.ts` and
//!   `workbench/api/test/browser/mainThreadWebviewPanels.test.ts` when
//!   `ReactorSurfaceState` is compiled; otherwise it reports one `Unsupported`
//!   check. Panel creation/lookup, HTML, focus/visibility/ready/title updates,
//!   disposal, clearing and the view-provider/serializer registries are
//!   covered.
//! - `VSCode::Decorations` exercises the real `DecorationsState` per-URI
//!   decoration cache and known type-key registry against
//!   `workbench/services/decorations/test/browser/decorationsService.test.ts`,
//!   `workbench/api/common/extHostDecorations.ts`,
//!   `workbench/api/browser/mainThreadDecorations.ts`,
//!   `workbench/api/browser/mainThreadEditors.ts` and
//!   `workbench/api/common/extHostTextEditor.ts` when `ReactorDecorations` is
//!   compiled; otherwise it reports one `Unsupported` check. Empty state,
//!   per-URI set/read, the `FileDecoration` badge/tooltip/color/propagate
//!   fields, cache replacement, targeted clear, full snapshot, type-key
//!   registration and type-key survival across decoration clears are covered.
//! - `VSCode::LifecyclePhases` exercises the real `LifecyclePhase` handle
//!   against `workbench/services/lifecycle/common/lifecycle.ts` (phase numeric
//!   values and labels) and `lifecycleService.ts` (initial `Starting` phase,
//!   forward transitions and equal-phase idempotence) when `ReactorLifecycle`
//!   is compiled; otherwise it reports one `Unsupported` check.
//! - `VSCode::WhenClauses` exercises
//!   `VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::
//!   deserialize::{Evaluate::EvaluateClause::Fn, Parse::Fn, Serialize::Fn,
//!   Negate::Fn, Implies::Fn, Normalize::Fn, Compare::Equals}` against
//!   `platform/contextkey/test/common/contextkey.test.ts` and the semantics in
//!   `platform/contextkey/common/contextkey.ts`: bare-key truthiness,
//!   equality/negation, loose equality, regex matching (including the
//!   `"undefined"`/`"null"` subjects and `i`/`m`/`s` flags), boolean
//!   precedence, strict `in`/`not in` membership (with the Windows
//!   case-insensitive `file:///` branch), numeric/text comparisons,
//!   true/false normalization, canonical `serialize()`, `negate()`,
//!   `implies()` and normalization/distribution. No reactor feature is
//!   required.
//! - `VSCode::WorkspaceFolders` exercises the real `WorkSpaceFolderStateDTO`
//!   raw helpers (`ExtractFolderName`, `GetDisplayName`, `IsRoot`, `New`)
//!   against `platform/workspace/common/workspace.ts` and
//!   `platform/workspace/test/common/workspace.test.ts` (`toWorkspaceFolder`
//!   and `toWorkspaceFolders` names and indexes). No reactor feature is
//!   required.
//! - `VSCode::WorkspaceTrust` exercises the real `WorkspaceState` trust flag
//!   against `workbench/services/workspaces/common/workspaceTrust.ts` and
//!   `workbench/services/workspaces/test/common/workspaceTrust.test.ts` when
//!   `ReactorWorkspaceState` is compiled; otherwise it reports one
//!   `Unsupported` check. Initial untrusted state, grant/revoke transitions,
//!   repeated-write idempotence, cloned-handle sharing and independence from
//!   folder/configuration/active-document/window writes are covered.
//! - `VSCode::LanguageDetection` exercises
//!   `VSCode::workbench::services::languageDetection::browser::
//!   languageDetectionWorkerServiceImpl::LanguageDetectionService::
//!   getLanguageId::Fn` against the vendored built-in language contributions
//!   under `extensions/*/package.json` and
//!   `editor/common/services/languagesAssociations.ts`: extension associations,
//!   exact filename associations, longest-suffix matching, lowercased paths and
//!   the `"plaintext"` fallback. No reactor feature is required.
//! - `VSCode::TextPositions` exercises
//!   `VSCode::editor::common::core::text::positionToOffsetImpl::
//!   PositionOffsetTransformer::getOffset::{ComputeLineOffsets::Fn,
//!   LinePosToOffset::Fn}` against
//!   `editor/common/core/text/positionToOffsetImpl.ts`: line starts after every
//!   `\n`, CRLF line text ending before `\r`, trailing terminators and UTF-16
//!   columns mapped to UTF-8 byte offsets. No reactor feature is required.
//! - `GapSuites()` builds the historical gap-inventory suites (filesystem,
//!   configuration, workspace, storage). Every entry now delegates to the real
//!   oracle check in `Suites()` that realizes the behaviour and re-emits its
//!   verdict, so no entry is a hard-coded pass and no assertion is duplicated.
//!   `Suites()` deliberately excludes them so registering `Suites()` in the
//!   report keeps the report's zero-failure, zero-gap invariant; register
//!   `GapSuites()` separately when the gap inventory should be visible.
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
//!   terminal-registry/replay, debug-breakpoint/session, extension-registry
//!   command/proposed-API, task-provider/execution, open-document/text-model,
//!   scanned-extension-registry, language-provider/selector, tree-view
//!   registration/visibility/presentation and webview panel/content/
//!   registration surfaces are encoded, together with the decoration cache and
//!   type-key registry, lifecycle phases, when-clause evaluation, workspace
//!   folder naming/index helpers and the workspace trust flag.
//! - `VSCode::TreeViews` covers the view-level registry row plus per-item
//!   expansion, ordered selection and checkbox state. VS Code's tree item
//!   children/handles, active-item focus, refresh-event payloads and scroll or
//!   column state remain owned by the stock renderer/extension host and are not
//!   asserted. Mountain's byte caps on view identifiers and text fields are
//!   Mountain validation, not VS Code expectations, and are not asserted.
//! - `VSCode::Webviews` covers the panel row and the view-provider/serializer
//!   tables only. VS Code throws when a second serializer or view provider is
//!   registered for the same key, while Mountain replaces the existing row, so
//!   duplicate-key registration is not asserted. Mountain's per-panel runtime
//!   bookkeeping (`WebviewRuntime`, clusters), its legacy-URI rewriting
//!   absence, its verbatim option storage and its DTO byte caps are Mountain
//!   behaviour, not VS Code expectations, and are not asserted.
//! - `VSCode::Decorations` stores arbitrary JSON per URI; VS Code's
//!   `FileDecoration.validate`, provider weighting/merging, bubbling,
//!   cancellation and change events are not modelled. The type-key registry has
//!   no remove operation, so `$removeTextEditorDecorationType` is not asserted.
//!   Mountain's byte caps on keys are Mountain validation and are not asserted.
//! - `VSCode::LifecyclePhases` does not assert the lower-phase case: VS Code's
//!   `phase` setter throws `'Lifecycle cannot go backwards'` while Mountain
//!   ignores lower and equal requests. `when(phase)` barriers, `PhaseNotify`,
//!   startup kind and shutdown events are outside the suite.
//! - `VSCode::WhenClauses` asserts evaluation, `serialize`, `negate`, `implies`
//!   and normalization; `Key::SpecificityOf` and `Key::NormalizeKeyExpression`
//!   are keybinding helpers and are not asserted. Regex flags other than
//!   `i`/`m`/`s` are dropped by the tokenizer, backreferences/look-around do
//!   not compile with Rust's regex engine, and array/object literal operands
//!   are not expressible in the clause grammar. Constant platform keys
//!   (`isMac`, `isWindows`, ...) are not substituted at parse time and evaluate
//!   from the context snapshot. The Windows case-insensitive file-URI
//!   membership branches (`contextkey.test.ts:188-199`, `:216-221`) are
//!   asserted only on Windows; other platforms report one `Unsupported` check
//!   for that entry.
//! - `VSCode::WorkspaceFolders` asserts naming and identity only. Mountain's
//!   folder-name byte cap, folder-index cap, `FromPath` directory probe and
//!   `UpdateName` are Mountain validation or mutation helpers, not VS Code
//!   expectations, and are not asserted.
//! - `VSCode::WorkspaceTrust` asserts only the in-memory trust flag. The
//!   persistence helpers `WorkspaceTrustStorageKey`,
//!   `LoadPersistedWorkspaceTrust` and `PersistWorkspaceTrust` require a full
//!   `MountainEnvironment` with a Tauri `AppHandle` and are not exercised.
//!   Mountain's `workspace.trust.<identifier>` storage key is Mountain-specific
//!   and differs from VS Code's `content.trust.model.key`
//!   (`workspaceTrust.ts:43`); neither format is asserted. The fresh state is
//!   fixed untrusted rather than derived from
//!   `security.workspace.trust.emptyWindow`. Trust change events, transition
//!   participants, trusted-folder lists, remote authority trust and
//!   `acceptsOutOfWorkspaceFiles` are not modelled by `WorkspaceState` and are
//!   not asserted.
//! - Search helpers are not added as passing suites: `FileSearchURLs` dedupes
//!   file URIs while `workbench/api/test/browser/mainThreadSearch.test.ts:
//!   65-90` expects duplicates and ordering preserved across batches, and
//!   `TextSearchMatches` flattens batches without the per-resource merge
//!   asserted at `:132-157`. Those divergences belong in gap diagnostics, not
//!   `Suites()`.
//! - `VSCode::FileSystem` URI checks assert the decoded payload fields and the
//!   `URI::toString::{Fn, Fn_With}` / `URI::fsPath::{Fn, Fn_With}` renderers
//!   over those payloads. `URI::toString` does not hold VS Code's cached
//!   `external` string, and lone UTF-16 surrogates from the upstream minimal
//!   encoding table cannot be represented in Rust `str` and are omitted.
//!   `URI::fsPath` Windows separator cases report one `Unsupported` check on
//!   other platforms.
//! - `VSCode::LanguageDetection` asserts built-in associations only;
//!   `filenamePatterns` globs, first-line/shebang detection, file content and
//!   runtime-registered languages are not modelled by the helper.
//! - `VSCode::TextPositions` asserts line-start offsets and position-to-offset
//!   resolution only. Mountain returns UTF-8 byte offsets while VS Code returns
//!   UTF-16 code-unit offsets, so non-ASCII cases assert the byte equivalent of
//!   the same position.
//! - The gap suites are diagnostics, not certifications: a `Failed` or `Gap`
//!   check means Mountain does not match the cited VS Code expectation today.
//! - Expected values that are platform-specific follow the vendored test's
//!   `isWindows` branch; the non-Windows branch of those checks reports
//!   `Unsupported` because Land's conformance target is Windows.

pub mod Check;

mod Configuration;

mod Debug;

mod Decorations;

mod Diagnostics;

mod Documents;

mod ExtensionState;

mod FileSystem;

mod Gaps;

mod Keybindings;

mod LanguageDetection;

mod LifecyclePhases;

mod NavigationHistory;

mod OutputChannels;

mod ProviderRegistration;

mod ScannedExtensions;

mod Storage;

mod Tasks;

mod TerminalState;

mod TextPositions;

mod TreeViews;

mod Webviews;

mod WhenClauses;

mod WorkingCopy;

mod Workspace;

mod WorkspaceFolders;

mod WorkspaceTrust;

use Reactor::Conformance::Suite;

/// Builds the twenty-five VS Code-derived parity suites in fixed report order.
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
		Tasks::Fn(),
		Documents::Fn(),
		ScannedExtensions::Fn(),
		ProviderRegistration::Fn(),
		TreeViews::Fn(),
		Webviews::Fn(),
		Decorations::Fn(),
		LifecyclePhases::Fn(),
		WhenClauses::Fn(),
		WorkspaceFolders::Fn(),
		WorkspaceTrust::Fn(),
		LanguageDetection::Fn(),
		TextPositions::Fn(),
	]
}

/// Builds the gap-inventory suites for known VS Code divergences and missing
/// capabilities. These are excluded from `Suites()`.
pub fn GapSuites() -> Vec<Suite> { Gaps::Suites() }
