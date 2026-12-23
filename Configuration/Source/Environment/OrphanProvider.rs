//! # LibraryMountain::Environment::OrphanProvider: host implementations for the orphan Common contracts
//!
//! ## Contract
//!
//! - Implements the four Common contracts that previously had zero host
//!   implementers: `Decoration::Trait`, `UriHandler::Trait`, `Progress::Trait`
//!   and `Terminal::ShellIntegration::Trait`.
//! - `Decoration::Trait`: registration and unregistration store the ext-host
//!   provider handle in `Extension.ProviderRegistration.LanguageProviders` as
//!   a `FileDecoration` provider (the same registry the
//!   `registerDecorationProvider` boundary uses), and
//!   `ProvideFileDecoration` delegates to
//!   `LanguageFeature::Registry::Trait::ProvideFileDecoration` so the
//!   `$provideFileDecoration` reverse call reaches the matching provider.
//! - `UriHandler::Trait`: URI handlers and external URI openers are stored in
//!   `Feature.MainThread.Services.UriOpeners` (`uriHandler:<handle>` and the
//!   opener id; openers are the unified multi-opener registry consulted by
//!   `NativeHost/OpenExternal`, which evaluates `ExtHostUriOpeners.$canOpenUri`
//!   before opening); `RegisterUriHandler` mints a host handle with
//!   `ApplicationState::GetNextProviderHandle` and stores the caller's provider
//!   handle beside it. `OpenExternal` and `AsExternalUri` delegate to
//!   `Environment::Values::Trait`.
//! - `Progress::Trait`: progress reports live in
//!   `ApplicationState.Feature.MainThread.Services.ProgressReports` keyed by a
//!   monotonic handle minted from `Services.NextProgressID` and are mirrored
//!   to Sky as `sky://progress/start`, `sky://notification/progress-update`
//!   and `sky://notification/progress-end`; report/end for an unknown handle
//!   is an idempotent `Ok(())`.
//! - `Terminal::ShellIntegration::Trait`: shell-integration registrations live
//!   in `ApplicationState.Feature.MainThread.Services.ShellIntegrations` keyed
//!   by the terminal id; `GetShellIntegration`
//!   answers `Ok(None)` until a provider is registered for a live terminal and
//!   otherwise reports the terminal's cwd and shell type;
//!   `ExecuteCommand` writes `CommandLine` plus CR into the terminal's PTY
//!   input channel and returns `FeatureNotAvailable` when no shell integration
//!   is registered, the terminal is missing, or its input channel is absent;
//!   `GetShellType` maps the terminal's shell label to `TerminalShellType`
//!   (`None` when unknown).
//! - Refuses a shell-integration registration for an unknown terminal and a
//!   command on a terminal without a PTY input channel with
//!   `FeatureNotAvailable` (mechanism: `Result`).
//! - `Clear_On_Reconnect(<Environment>)`: drops every URI handler/opener,
//!   progress report and shell-integration registration and unregisters every
//!   `FileDecoration` provider from
//!   `ApplicationState.Extension.ProviderRegistration`; the new Cocoon channel
//!   calls it from `CocoonService::open_channel_from_mountain` so a restarted
//!   extension host starts from an empty orphan registry instead of routing
//!   callbacks to handles from the dead host.
//!
//! ## Limits
//!
//! - Progress, URI-handler/opener and shell-integration registrations live in
//!   `ApplicationState` (in memory only, not persisted across restarts). They
//!   are cleared when a new Cocoon channel opens; a host that never opens that
//!   channel (no extension host) keeps its entries until the process exits.
//!   Handles are only unique per process.
//! - `Clear_On_Reconnect` removes only `FileDecoration` entries from the shared
//!   language-provider registry; language-feature providers are cleared by
//!   their own registration lifecycle, not here.
//! - URI handler registrations do not send the `uri.handle` reverse call
//!   themselves: the workbench/DeepLink route owns dispatch through
//!   `Protocol/Reverse`.
//! - `GetShellIntegration` does not track rich command detection or trust
//!   state from OSC 633 sequences; it reports the terminal's cwd and shell
//!   type with `isTrusted: true` and `hasRichCommandDetection: false`.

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
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Drops the orphan-contract state when a new Cocoon channel opens.
///
/// Called from `CocoonService::open_channel_from_mountain` after stale
/// outbound channels are superseded. The restarted extension host re-registers
/// its URI handlers, progress reports, shell integrations and file-decoration
/// providers; any entry still present here belongs to the dead host. The
/// legacy scheme-keyed `Feature.ExternalURIOpeners` mirror is cleared too so a
/// stale opener cannot survive a reconnect after `UriOpeners` is emptied.
pub fn Clear_On_Reconnect(Environment:&MountainEnvironment) {
	let Services = &Environment.ApplicationState.Feature.MainThread.Services;

	Services.UriOpeners.Clear();

	{
		let LegacyOpeners =
			&Environment.ApplicationState.Feature.ExternalURIOpeners;

		let mut LegacySchemes:Vec<String> = Vec::new();

		let _ = LegacyOpeners.scan::<String, ()>(.., |Scheme, _| {
			LegacySchemes.push(Scheme.to_string());

			std::ops::ControlFlow::Continue(())
		});

		for Scheme in LegacySchemes {
			LegacyOpeners.remove(&Scheme);
		}
	}

	Services.ProgressReports.Clear();

	Services.ShellIntegrations.Clear();

	// The restarted extension host re-registers its terminal providers from
	// scratch; drop the previous host's callback phases so
	// `Terminal.GetProviders`/`TerminalProviderPhasesSnapshot` cannot report
	// stale Requested/Reply/Activated rows.
	crate::Environment::TerminalProvider::ClearTerminalProviderPhases();

	let Registration = &Environment.ApplicationState.Extension.ProviderRegistration;

	let mut DecorationHandles:Vec<u64> = Vec::new();

	let _ = Registration.LanguageProviders.scan::<u64, ()>(
		..,
		|Handle, Provider| {
			if matches!(
				&Provider.ProviderType,
				ProviderType::Enum::FileDecoration
			) {
				DecorationHandles.push(*Handle);
			}

			std::ops::ControlFlow::Continue(())
		},
	);

	for Handle in DecorationHandles {
		Registration.UnregisterProvider(Handle as u32);
	}
}

/// Maps a terminal shell label to `TerminalShellType`.
fn ShellTypeOf(Name:&str) -> Option<Terminal::ShellIntegration::DTO::TerminalShellType> {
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

#[async_trait]
impl Decoration::Trait for MountainEnvironment {
	/// Registers the ext-host file-decoration provider under `ProviderHandle`.
	async fn RegisterFileDecorationProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier:json!(SideCarIdentifier.clone()),

			Handle:ProviderHandle,

			Options:None,

			ProviderType:ProviderType::Enum::FileDecoration,

			Selector:json!([{ "language": "*" }]),

			SideCarIdentifier,
		};

		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		Ok(())
	}

	/// Removes the file-decoration provider registered under `ProviderHandle`.
	async fn UnregisterFileDecorationProvider(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProvider(ProviderHandle);

		Ok(())
	}

	/// Asks the matching `FileDecoration` provider for `ResourceURI`.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		<MountainEnvironment as Common::LanguageFeature::Registry::Trait>::ProvideFileDecoration(
			self,
			ResourceURI,
		)
		.await
	}
}

#[async_trait]
impl UriHandler::Trait for MountainEnvironment {
	/// Stores a URI handler for `Scheme` under `ProviderHandle`.
	async fn RegisterUriHandler(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<u32, Error_Common::Enum> {
		let Handle = self.ApplicationState.GetNextProviderHandle();

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Insert(
				format!("uriHandler:{}", Handle),

				json!({
					"handle": Handle,
					"kind": "uriHandler",
					"providerHandle": ProviderHandle,
					"scheme": Scheme,
					"sideCarIdentifier": SideCarIdentifier,
				}),
			);

		Ok(Handle)
	}

	/// Removes the URI handler registered under `Handle`.
	async fn UnregisterUriHandler(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Remove(&format!("uriHandler:{}", Handle));

		Ok(())
	}

	/// Stores an external URI opener registration keyed by `OpenerID`.
	async fn RegisterExternalUriOpener(
		&self,

		OpenerID:String,

		Schemes:Vec<String>,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Insert(
				OpenerID.clone(),

				json!({
					"extensionId": SideCarIdentifier,
					"id": OpenerID,
					"kind": "externalUriOpener",
					"options": Options,
					"providerHandle": ProviderHandle,
					"schemes": Schemes,
				}),
			);

		Ok(())
	}

	/// Removes the external URI opener identified by `OpenerID`.
	async fn UnregisterExternalUriOpener(
		&self,

		OpenerID:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Remove(&OpenerID);

		Ok(())
	}

	/// Opens `URI` through the host's OS opener.
	async fn OpenExternal(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<bool, Error_Common::Enum> {
		<MountainEnvironment as Common::Environment::Values::Trait>::OpenExternal(
			self,
			URI,
			Options,
		)
		.await
	}

	/// Resolves `URI` through the host's environment values implementation.
	async fn AsExternalUri(
		&self,

		URI:Url,
	) -> Result<Url, Error_Common::Enum> {
		<MountainEnvironment as Common::Environment::Values::Trait>::AsExternalUri(
			self, URI,
		)
		.await
	}
}

#[async_trait]
impl Progress::Trait for MountainEnvironment {
	/// Begins a progress report and returns its handle.
	async fn BeginProgress(
		&self,

		Location:Progress::DTO::ProgressLocation,

		Options:Value,
	) -> Result<u32, Error_Common::Enum> {
		let Services = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = Services.NextProgressID.Next() as u32;

		Services.ProgressReports.Insert(
			Handle.to_string(),

			json!({
				"handle": Handle,
				"location": Location,
				"options": Options.clone(),
			}),
		);

		let Title = Options
			.get("title")
			.and_then(Value::as_str)
			.unwrap_or("");

		let Cancellable = Options
			.get("cancellable")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let _ = self.ApplicationHandle.emit_to(
			"main",

			"sky://progress/start",

			json!({
				"cancellable": Cancellable,
				"handle": Handle,
				"id": Handle.to_string(),
				"location": Location,
				"title": Title,
			}),
		);

		Ok(Handle)
	}

	/// Updates the stored progress report and mirrors it to Sky.
	async fn ReportProgress(
		&self,

		Handle:u32,

		Report:Value,
	) -> Result<(), Error_Common::Enum> {
		let Message = Report
			.get("message")
			.and_then(Value::as_str)
			.unwrap_or("");

		let Increment = Report
			.get("increment")
			.and_then(Value::as_f64)
			.unwrap_or(0.0);

		let Known = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ProgressReports
			.Update(&Handle.to_string(), |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert("lastReport".to_string(), Report.clone());
				}
			});

		if Known {
			let _ = self.ApplicationHandle.emit_to(
				"main",

				"sky://notification/progress-update",

				json!({
					"id": Handle.to_string(),
					"increment": Increment,
					"message": Message,
				}),
			);
		}

		Ok(())
	}

	/// Removes the stored progress report and closes it in Sky.
	async fn EndProgress(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		let Removed = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ProgressReports
			.Remove(&Handle.to_string())
			.is_some();

		if Removed {
			let _ = self.ApplicationHandle.emit_to(
				"main",

				"sky://notification/progress-end",

				json!({ "id": Handle.to_string() }),
			);
		}

		Ok(())
	}
}

#[async_trait]
impl Terminal::ShellIntegration::Trait for MountainEnvironment {
	/// Registers a shell-integration provider for an existing terminal.
	async fn RegisterShellIntegration(
		&self,

		TerminalID:u64,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if self.ApplicationState.Feature.Terminals.Get(TerminalID).is_none() {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Terminal::ShellIntegration::RegisterShellIntegration({})",
					TerminalID
				),
			});
		}

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.ShellIntegrations
			.Insert(
				TerminalID.to_string(),

				json!({
					"providerHandle": ProviderHandle,
					"sideCarIdentifier": SideCarIdentifier,
					"terminalId": TerminalID,
				}),
			);

		Ok(())
	}

	/// Reports the terminal's cwd and shell type when a provider is registered.
	async fn GetShellIntegration(
		&self,

		TerminalID:u64,
	) -> Result<Option<Value>, Error_Common::Enum> {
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

		let Cwd = Terminal
			.CurrentWorkingDirectory
			.as_ref()
			.and_then(|Path| Path.to_str().map(str::to_string));

		let ShellType = Terminal
			.ShellType
			.as_deref()
			.and_then(ShellTypeOf);

		Ok(Some(json!({
			"cwd": Cwd,
			"hasRichCommandDetection": false,
			"isTrusted": true,
			"shellType": ShellType,
		})))
	}

	/// Writes `CommandLine` to the terminal's PTY input channel.
	async fn ExecuteCommand(
		&self,

		TerminalID:u64,

		CommandLine:String,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.ShellIntegrations
			.Contains(&TerminalID.to_string())
		{
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Terminal::ShellIntegration::ExecuteCommand({}):not-registered",
					TerminalID
				),
			});
		}

		let Some(Terminal) =
			self.ApplicationState.Feature.Terminals.Get(TerminalID)
		else {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Terminal::ShellIntegration::ExecuteCommand({})",
					TerminalID
				),
			});
		};

		let Some(Sender) = Terminal.PTYInputTransmitter else {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Terminal::ShellIntegration::ExecuteCommand({}):no-input-channel",
					TerminalID
				),
			});
		};

		Sender
			.send(format!("{}\r", CommandLine))
			.await
			.map_err(|Error| Error_Common::Enum::ExternalServiceError {
				ServiceName:"terminal".to_string(),

				Description:Error.to_string(),
			})?;

		Ok(())
	}

	/// Returns the terminal's shell type, or `None` when unknown.
	async fn GetShellType(
		&self,

		TerminalID:u64,
	) -> Result<
		Option<Terminal::ShellIntegration::DTO::TerminalShellType>,
		Error_Common::Enum,
	> {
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
