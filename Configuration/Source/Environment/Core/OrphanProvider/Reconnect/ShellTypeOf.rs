//! # LibraryMountain::Environment::Core::OrphanProvider::Reconnect::ShellTypeOf: maps a terminal shell label to `TerminalShellType`

/// Maps a terminal shell label to `TerminalShellType`.
pub(crate) fn Fn(
	Name: &str,
) -> Option<
	Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType,
> {
	use Common::Services::Surface::Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType as TerminalShellType;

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

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use Common::{
	Decoration,
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
	Progress,
	Services::Surface::Terminal,
	URIHandler,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
