/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Registry.mjs: Ordered scenario manifest: check metadata and default-exported scenario bodies in registration order.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Registry
 */

import BootRepl from "./Boot/Repl.mjs";
import BootWorkbench from "./Boot/Workbench.mjs";
import CommandCatalog from "./Command/Catalog.mjs";
import CommandPaletteOpenAndExecute from "./Command/PaletteOpenAndExecute.mjs";
import ConsoleErrors from "./Console/Errors.mjs";
import DialogNativeAlert from "./Dialog/NativeAlert.mjs";
import EditorCommandOpenFile from "./Editor/CommandOpenFile.mjs";
import EditorExplorerOpenFile from "./Editor/ExplorerOpenFile.mjs";
import EditorKeyboardInput from "./Editor/KeyboardInput.mjs";
import EditorQuickOpenFile from "./Editor/QuickOpenFile.mjs";
import EditorTypingUndoAndSave from "./Editor/TypingUndoAndSave.mjs";
import ExtensionBuiltinCount from "./Extension/BuiltinCount.mjs";
import ExtensionUserDiscovery from "./Extension/UserDiscovery.mjs";
import ExtensionViewBuiltin from "./Extension/ViewBuiltin.mjs";
import HarnessPackageBinding from "./Harness/PackageBinding.mjs";
import IconCodicon from "./Icon/Codicon.mjs";
import IconFileIcons from "./Icon/FileIcons.mjs";
import KeybindingCtrlF from "./Keybinding/CtrlF.mjs";
import KeybindingCtrlP from "./Keybinding/CtrlP.mjs";
import KeybindingCtrlShiftP from "./Keybinding/CtrlShiftP.mjs";
import KeybindingLabels from "./Keybinding/Labels.mjs";
import LSPCompletion from "./LSP/Completion.mjs";
import LSPDiagnostics from "./LSP/Diagnostics.mjs";
import LSPHover from "./LSP/Hover.mjs";
import LSPLanguageIDs from "./LSP/LanguageIDs.mjs";
import MenuCheckboxTicks from "./Menu/CheckboxTicks.mjs";
import MenuKeybindingLabels from "./Menu/KeybindingLabels.mjs";
import NotificationToast from "./Notification/Toast.mjs";
import ReplCommandsSnapshot from "./Repl/CommandsSnapshot.mjs";
import ReplUISettingsResult from "./Repl/UISettingsResult.mjs";
import ReplWorkspaceConfig from "./Repl/WorkspaceConfig.mjs";
import SCMChangesTree from "./SCM/ChangesTree.mjs";
import SCMProviderUniqueness from "./SCM/ProviderUniqueness.mjs";
import SearchView from "./Search/View.mjs";
import SettingUI from "./Setting/UI.mjs";
import StateSnapshots from "./State/Snapshots.mjs";
import TaskList from "./Task/List.mjs";
import TaskPalettePicker from "./Task/PalettePicker.mjs";
import TaskRunScratch from "./Task/RunScratch.mjs";
import TerminalCreateOutput from "./Terminal/CreateOutput.mjs";
import TerminalKillReaps from "./Terminal/KillReaps.mjs";
import ThemeApplied from "./Theme/Applied.mjs";
import ThemeSwitch from "./Theme/Switch.mjs";
import ViewOutput from "./View/Output.mjs";
import ViewProblems from "./View/Problems.mjs";
import ViewStatusBar from "./View/StatusBar.mjs";
import ViewStatusBarContract from "./View/StatusBarContract.mjs";
import ViewUniqueIDs from "./View/UniqueIDs.mjs";
import WorkspaceFiles from "./Workspace/Files.mjs";
import WorkspaceSnapshot from "./Workspace/Snapshot.mjs";

export default [
	{
		area: "boot",
		id: "boot.repl",
		meta: { owner: "Mountain DebugREPL", quick: true },
		run: BootRepl,
		title: "Rust REPL ping/state: ready=true and expected PID",
	},
	{
		area: "boot",
		id: "boot.workbench",
		meta: { owner: "Sky workbench / Mountain WindowBuild", quick: true },
		run: BootWorkbench,
		title: "Workbench DOM mounted and document complete",
	},
	{
		area: "state",
		id: "state.snapshots",
		meta: { owner: "Mountain state snapshots", quick: true },
		run: StateSnapshots,
		title: "REPL snapshots app/workspace/dto/window/gates parse and agree on PID/readiness",
	},
	{
		area: "workspace",
		id: "workspace.snapshot",
		meta: { owner: "Mountain workspace state", quick: true },
		run: WorkspaceSnapshot,
		title: "Workspace snapshot is the scratch folder with the stock workspace-trust state (untrusted on a fresh profile)",
	},
	{
		area: "workspace",
		id: "workspace.files",
		meta: { owner: "scratch workspace fixture", quick: true },
		run: WorkspaceFiles,
		title: "Scratch folder on disk contains the expected sample files",
	},
	{
		area: "commands",
		id: "commands.catalog",
		meta: { owner: "Sky command service", quick: true },
		run: CommandCatalog,
		title: "Workbench command registry exposes the expected command ids",
	},
	{
		area: "repl",
		id: "repl.commands-snapshot",
		meta: { owner: "Mountain DebugREPL Snapshot/Commands.rs", quick: true },
		run: ReplCommandsSnapshot,
		title: "REPL `commands` snapshot returns the live workbench catalog",
	},
	{
		area: "repl",
		id: "repl.workspace-config",
		meta: {
			owner: "Mountain DebugREPL Snapshot/Configuration.rs",
			quick: true,
		},
		run: ReplWorkspaceConfig,
		title: "REPL `config` exposes workspace settings from scratch/.vscode/settings.json",
	},
	{
		area: "extensions",
		id: "extensions.builtin-count",
		meta: { owner: "built-in extensions / packaging", quick: true },
		run: ExtensionBuiltinCount,
		title: "Scanned built-in extensions count > 0",
	},
	{
		area: "extensions",
		id: "extensions.user-discovery",
		meta: { owner: "extension scan / VSIX install", quick: true },
		run: ExtensionUserDiscovery,
		title: "User extension dir ~/.fiddee/extensions is scanned and its extensions discovered",
	},
	{
		area: "extensions",
		id: "extensions.view-builtin",
		meta: { owner: "extensions view / built-in extensions" },
		run: ExtensionViewBuiltin,
		title: "Extensions view @builtin search shows built-in extensions",
	},
	{
		area: "icons",
		id: "icons.codicon",
		meta: { owner: "icons / codicon assets", quick: true },
		run: IconCodicon,
		title: "Codicon font loaded, codicon DOM rendered and codicon.ttf fetched",
	},
	{
		area: "icons",
		id: "icons.file-icons",
		meta: { owner: "icons / file icon theme" },
		run: IconFileIcons,
		title: "Explorer file icons render via the active file icon theme (font ::before glyph or image background/mask)",
	},
	{
		area: "theme",
		id: "theme.applied",
		meta: { owner: "theme service", quick: true },
		run: ThemeApplied,
		title: "A color theme is applied to the workbench",
	},
	{
		area: "theme",
		id: "theme.switch",
		meta: { owner: "theme / built-in theme contributions" },
		run: ThemeSwitch,
		title: "Color theme can be switched (toggle light/dark) and restored",
	},
	{
		area: "keybindings",
		id: "keybindings.labels",
		meta: {
			owner: "keybinding platform / default keybindings",
			quick: true,
		},
		run: KeybindingLabels,
		title: "Windows keybinding labels resolve for core commands (Ctrl+P/F/S/Z etc.)",
	},
	{
		area: "keybindings",
		id: "keybindings.ctrl-shift-p",
		meta: { owner: "keybinding platform / Mountain WindowBuild" },
		run: KeybindingCtrlShiftP,
		title: "Ctrl+Shift+P reaches VS Code and opens the Command Palette",
	},
	{
		area: "keybindings",
		id: "keybindings.ctrl-p",
		meta: { owner: "keybinding platform / default keybindings" },
		run: KeybindingCtrlP,
		title: "Ctrl+P reaches VS Code and opens Quick Open",
	},
	{
		area: "keybindings",
		id: "keybindings.ctrl-f",
		meta: { owner: "keybinding platform / default keybindings" },
		run: KeybindingCtrlF,
		title: "Ctrl+F with an open, focused editor opens the editor Find widget (.find-widget)",
	},
	{
		area: "menus",
		id: "menu.checkbox-ticks",
		meta: { owner: "menus / workbench CSS", quick: true },
		run: MenuCheckboxTicks,
		title: "Menu checkboxes draw exactly one visible .menu-item-check tick only when checked (none on plain/unchecked items)",
	},
	{
		area: "menus",
		id: "menu.keybinding-labels",
		meta: {
			owner: "keybinding platform / default keybindings",
			quick: true,
		},
		run: MenuKeybindingLabels,
		title: "Edit menu shows non-empty Windows keybinding labels (no macOS symbols)",
	},
	{
		area: "editor",
		id: "explorer.open-file",
		meta: { owner: "Explorer / editor service" },
		run: EditorExplorerOpenFile,
		title: "Clicking README.md in Explorer opens the editor with disk content",
	},
	{
		area: "editor",
		id: "quickopen.open-file",
		meta: { owner: "Quick Open / editor service" },
		run: EditorQuickOpenFile,
		title: "Quick Open (workbench.action.quickOpen) filters and opens README.md",
	},
	{
		area: "editor",
		id: "commands.open-file",
		meta: { owner: "editor service / REPL ui" },
		run: EditorCommandOpenFile,
		title: "vscode.open via REPL `ui` opens src/index.ts with disk content",
	},
	{
		area: "editor",
		id: "editor.keyboard-input",
		meta: {
			owner: "Sky/Rest editor input (EditContext) / Rest Configure::EditContext",
		},
		run: EditorKeyboardInput,
		title: "Real CDP keyboard input (EditContext or text area) updates the editor model",
	},
	{
		area: "editor",
		id: "editor.typing-undo-save",
		meta: { owner: "editor model / file save" },
		run: EditorTypingUndoAndSave,
		title: "Typing, undo, and save work on a scratch temp file (cleaned up)",
	},
	{
		area: "commands",
		id: "palette.open-and-execute",
		meta: { owner: "Command Palette / settings editor" },
		run: CommandPaletteOpenAndExecute,
		title: "F1 opens the Command Palette, filters, and executes Preferences: Open Settings (UI)",
	},
	{
		area: "settings",
		id: "settings.ui",
		meta: { owner: "settings editor" },
		run: SettingUI,
		title: "Settings UI opens filtered to editor.fontSize and shows the setting",
	},
	{
		area: "repl",
		id: "repl.ui-settings-result",
		meta: { owner: "Mountain DebugREPL / settings command" },
		run: ReplUISettingsResult,
		title: "REPL `ui workbench.action.openSettings` returns a serializable ok reply",
	},
	{
		area: "lsp",
		id: "lsp.language-ids",
		meta: { owner: "built-in extensions / language features" },
		run: LSPLanguageIDs,
		title: "Opened TS/JS/JSON files get their language ids (typescript/javascript/json)",
	},
	{
		area: "lsp",
		id: "lsp.hover",
		meta: { owner: "LSP / built-in extensions" },
		run: LSPHover,
		title: "Hover on src/index.ts shows TypeScript type information",
	},
	{
		area: "lsp",
		id: "lsp.completion",
		meta: { owner: "LSP / built-in extensions" },
		run: LSPCompletion,
		title: "Trigger Suggest on src/index.ts offers completions",
	},
	{
		area: "lsp",
		id: "lsp.diagnostics",
		meta: { owner: "LSP / built-in extensions" },
		run: LSPDiagnostics,
		title: "TypeScript and JSON syntax/type errors produce diagnostics",
	},
	{
		area: "search",
		id: "search.view",
		meta: { owner: "Search service / Sky bridge" },
		run: SearchView,
		title: "Search view runs a workspace text search and returns results",
	},
	{
		area: "scm",
		id: "scm.provider-uniqueness",
		meta: { owner: "SCM service / git provider registration" },
		run: SCMProviderUniqueness,
		title: "SCM exposes exactly one git provider with unique handles and stable registration across settle and sky:replay-events",
	},
	{
		area: "scm",
		id: "scm.changes-tree",
		meta: { owner: "git extension / SCM changes tree" },
		run: SCMChangesTree,
		title: "Git Changes tree shows real modified/untracked rows, unique identities and working Stage/Unstage/Open actions",
	},
	{
		area: "terminal",
		id: "terminal.create-output",
		meta: { owner: "terminal / Sky-Mountain pty bridge" },
		run: TerminalCreateOutput,
		title: "Integrated terminal creates a PowerShell instance and echoes a command",
	},
	{
		area: "terminal",
		id: "terminal.kill-reaps",
		meta: { owner: "terminal / localPty process lifecycle" },
		run: TerminalKillReaps,
		title: "Killing the smoke terminal removes the instance and reaps its pty process",
	},
	{
		area: "tasks",
		id: "tasks.list",
		meta: { owner: "tasks agent / TaskService" },
		run: TaskList,
		title: "TaskService.getWorkspaceTasks resolves with the scratch .vscode/tasks.json tasks",
	},
	{
		area: "tasks",
		id: "tasks.palette-picker",
		meta: { owner: "tasks agent / task picker" },
		run: TaskPalettePicker,
		title: 'Command Palette "Tasks: Run Task" opens a picker listing the scratch tasks',
	},
	{
		area: "tasks",
		id: "tasks.run-scratch",
		meta: { owner: "tasks agent / task execution" },
		run: TaskRunScratch,
		title: "Scratch: run JS tests task executes and reports passing tests",
	},
	{
		area: "notifications",
		id: "notifications.toast",
		meta: { owner: "Notification service / workbench toasts" },
		run: NotificationToast,
		title: "Workbench notification toast is shown and can be dismissed with its close button",
	},
	{
		area: "views",
		id: "output.view",
		meta: { owner: "panel / Output view" },
		run: ViewOutput,
		title: "Output view opens in the panel and renders",
	},
	{
		area: "views",
		id: "problems.view",
		meta: { owner: "panel / Problems view" },
		run: ViewProblems,
		title: "Problems view opens in the panel and shows its empty/result state",
	},
	{
		area: "views",
		id: "statusbar",
		meta: { owner: "status bar" },
		run: ViewStatusBar,
		title: "Status bar renders with editor cursor/language/indent items",
	},
	{
		area: "views",
		id: "statusbar.contract",
		meta: { owner: "status bar / status bar contribution registry" },
		run: ViewStatusBarContract,
		title: "Status bar items have unique ids/aria/text, all core items exactly once with semantic values, and exactly one Prettier item in default env",
	},
	{
		area: "views",
		id: "dom.unique-ids",
		meta: {
			owner: "workbench DOM / status bar / SCM / extension view contributions",
		},
		run: ViewUniqueIDs,
		title: "Every DOM id under .monaco-workbench is unique (including ids observed during the suite) and workbench parts appear once",
	},
	{
		area: "dialogs",
		id: "alert.native",
		meta: { owner: "Mountain native dialogs / REPL alert" },
		run: DialogNativeAlert,
		title: "Native alert via REPL `alert` appears and is dismissed with Win32 BM_CLICK",
	},
	{
		area: "harness",
		id: "package.binding",
		meta: { owner: "packaged verification harness", quick: true },
		run: HarnessPackageBinding,
		title: "Evidence is bound to the packaged executable SHA-256 and attached REPL PID when expectations are supplied",
	},
	{
		area: "console",
		id: "console.errors",
		meta: { owner: "renderer console / background services", quick: true },
		run: ConsoleErrors,
		title: "No error-level console entries/exceptions were observed during the run",
	},
];
