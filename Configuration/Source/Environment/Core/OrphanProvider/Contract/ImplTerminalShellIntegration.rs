//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplTerminalShellIntegration: registers a shell-integration provider for an existing terminal

#[async_trait]
impl Terminal::ShellIntegration::TerminalShellIntegrationTrait
	for MountainEnvironment
{
	/// Registers a shell-integration provider for an existing terminal.
	async fn RegisterShellIntegration(
		&self,

		TerminalID: u64,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if self.ApplicationState.Feature.Terminals.Get(TerminalID).is_none() {
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName: format!(
					"Terminal::ShellIntegration::RegisterShellIntegration({})",
					TerminalID
				),
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.ShellIntegrations,
			Insert(
				TerminalID.to_string(),
				json!({
					"providerHandle": ProviderHandle,
					"sideCarIdentifier": SideCarIdentifier,
					"terminalId": TerminalID,
				}),
			)
		);

		Ok(())
	}

	/// Reports the terminal's cwd and shell type when a provider is registered.
	async fn GetShellIntegration(
		&self,

		TerminalID: u64,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		if !self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ShellIntegrations
			.Contains(&TerminalID.to_string())
		{
			return Ok(None);
		}

		let Some(Terminal) =
			self.ApplicationState.Feature.Terminals.Get(TerminalID)
		else {
			return Ok(None);
		};

		let ShellType = Terminal.ShellType.as_deref().and_then(ShellTypeOf);

		Ok(Some(json!({
			"cwd": Terminal
			.CurrentWorkingDirectory
			.as_ref()
			.and_then(|Path| Path.to_str().map(str::to_string)),
			"hasRichCommandDetection": false,
			"isTrusted": true,
			"shellType": ShellType,
		})))
	}

	/// Writes `CommandLine` to the terminal's PTY input channel.
	async fn ExecuteCommand(
		&self,

		TerminalID: u64,

		CommandLine: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ShellIntegrations
			.Contains(&TerminalID.to_string())
		{
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName: format!(
					"Terminal::ShellIntegration::ExecuteCommand({}):not-registered",
					TerminalID
				),
			});
		}

		let Some(Terminal) =
			self.ApplicationState.Feature.Terminals.Get(TerminalID)
		else {
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName: format!(
					"Terminal::ShellIntegration::ExecuteCommand({})",
					TerminalID
				),
			});
		};

		let Some(Sender) = Terminal.PTYInputTransmitter else {
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName: format!(
					"Terminal::ShellIntegration::ExecuteCommand({}):no-input-channel",
					TerminalID
				),
			});
		};

		Sender.send(format!("{}\r", CommandLine)).await.map_err(|Error| {
			Error_Common::ErrorCommon::ExternalServiceError {
				ServiceName: "terminal".to_string(),

				Description: Error.to_string(),
			}
		})?;

		Ok(())
	}

	/// Returns the terminal's shell type, or `None` when unknown.
	async fn GetShellType(
		&self,

		TerminalID:u64,
	) -> Result<
		Option<Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType>,

		Error_Common::ErrorCommon,

	>{
		let Some(Terminal) =
			self.ApplicationState.Feature.Terminals.Get(TerminalID)
		else {
			return Ok(None);
		};

		let Some(ShellType) = Terminal.ShellType else {
			return Ok(None);
		};

		Ok(ShellTypeOf(&ShellType))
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
use super::super::Reconnect::ShellTypeOf::Fn as ShellTypeOf;
