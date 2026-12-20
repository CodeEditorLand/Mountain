//! # Mountain::IPC::DevLog::IsBenignEnoent: optional-probe path classifier
//!
//! ## Contract
//!
//! - `Fn(Path) -> bool`: `true` when `Path` contains any substring in
//!   `BenignEnoentSubstrings`.
//! - `MUST` treat the listed editor, extension, storage, config and
//!   external-editor probe paths as benign `ENOENT` noise.
//!
//! ## Limits
//!
//! - Substring match only: no filesystem access, path normalisation or platform
//!   awareness.
//! - The list is static; paths outside it return `false`.
//! Implementation detail: `BenignEnoentSubstrings` is read by `Fn` alone, so it
//! lives here rather than at its own address.

/// Path substrings recognised as optional probes.
const BenignEnoentSubstrings:&[&str] = &[
	"/.claude",

	"/.vscode",

	".claude/agents",

	".claude/settings.json",

	".claude/settings.local.json",

	".copilot/agents",

	".github/copilot",

	".github/agents",

	".vscode/settings.json",

	".vscode/launch.json",

	".vscode/extensions.json",

	".vscode/tasks.json",

	".vscode/mcp.json",

	".mcp.json",

	"agentPlugins",

	"agent-plugins",

	"chatEditingSessions",

	"chatSessions",

	"machineid",

	"terminalSuggestGlobalsCacheV2.json",

	"globalStorage",

	"/User/tasks.json",

	"/User/mcp.json",

	"/User/snippets",

	"/User/keybindings.json",

	"aiGeneratedWorkspaces.json",

	"/.git/config",

	"chatLanguageModels.json",

	"configurationDefaultsOverrides",

	"vscode-chat-images",

	"/output_20",

	"/network.log",

	"/renderer.log",

	"/views.log",

	"/notebook.rendering.log",

	"vscode://schemas-associations/",

	"vscodevim.vim/.registers",

	"/User/globalStorage/",

	"/chatEditingSessions/",

	"/User/prompts",

	"languageDetectionWorkerCache.json",

	"/Applications/Eclipse IDE.app",

	"/Applications/Eclipse.app",

	"/Applications/IntelliJ IDEA.app",

	"/Applications/IntelliJ IDEA CE.app",

	"/Applications/Sublime Text.app",

	"/Applications/Notepad++.app",

	"/Applications/Visual Studio Code.app",

	"/Applications/Xcode.app",

	"/.config/nvim/init.lua",

	"/.config/nvim/init.vim",

	"/.vimrc",

	"/.gvimrc",

	"/state.vscdb",

	"/state.vscdb-journal",

	"/User/workspaceStorage/",

	"/globalStorage/eamodio.gitlens",

	"/globalStorage/GitHub.copilot",

	"/globalStorage/GitHub.copilot-chat",

	"/globalStorage/Anthropic.claude-code",

	"/globalStorage/RooVeterinaryInc.roo-cline",

	".registers",

	"/Sky/Target/product.json",

	"/Rest/Target/product.json",
];

/// Whether `Path` contains any substring listed as an optional probe.
pub fn Fn(Path:&str) -> bool {

	BenignEnoentSubstrings.iter().any(|Needle| Path.contains(Needle))
}
