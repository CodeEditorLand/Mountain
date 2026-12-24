//! # LibraryMountain::Environment::Core::OrphanProvider::Reconnect::ShellTypeOf: leaf

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use Common::{
	Decoration,
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
	Progress,
	Terminal,
	UriHandler,
};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
/// Maps a terminal shell label to `TerminalShellType`.
pub(in crate::Environment::Core::OrphanProvider) fn Fn(
	Name:&str,
) -> Option<Terminal::ShellIntegration::DTO::TerminalShellType> {
	use Common::Terminal::ShellIntegration::DTO::TerminalShellType;

	match Name.trim().to_ascii_lowercase().as_str() {
		"" => None,

		"bash" => Some(TerminalShellType::Bash),

		"fish" => Some(TerminalShellType::Fish),

		"powershell" | "powershell.exe" | "pwsh" | "pwsh.exe" => {
			Some(TerminalShellType::PowerShell)
		},

		"zsh" => Some(TerminalShellType::Zsh),

		_ => Some(TerminalShellType::Unknown),
	}
}
