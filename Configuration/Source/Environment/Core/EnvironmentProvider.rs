//! # LibraryMountain::Environment::Core::EnvironmentProvider: `Environment::Values::EnvironmentValues` over host state
//!
//! ## Contract
//!
//! - `GetMachineID`: stable 16-hex-digit digest of the host machine name.
//! - `GetSessionID`: process-lifetime UUID stored in a `OnceLock`.
//! - `GetLanguage`: resolves the UI language: reads the `locale` configuration
//!   value from the effective configuration for a resource-less read (defaults
//!   < user < workspace < workspaceFolder layers < memory), then
//!   `VSCODE_NLS_CONFIG` (`resolvedLanguage`/`userLocale`/`locale`), `VSLANG`,
//!   `LC_ALL`, `LC_MESSAGES` and `LANG`, normalized to the VS Code
//!   language-pack spelling (`de_DE.UTF-8` -> `de`, `zh_CN.UTF-8` -> `zh-cn`),
//!   defaulting to `en`.
//! - `GetAppName`/`GetAppRoot`/`GetAppHost`: package name, Tauri resource
//!   directory (or the executable directory) and `"desktop"`.
//! - `GetURIScheme`: resolves `ProductURLProtocol` (runtime env over the
//!   generated environment table, default `fiddee`), lowercased and validated
//!   as an RFC 3986 scheme.
//! - `NormalizeLanguage(<Raw>) -> String`: normalizes one locale identifier to
//!   the `ExtHostInitData.environment.appLanguage` spelling (`C`/`POSIX`/empty
//!   -> `en`, English variants -> `en`, Chinese variants -> `zh-cn`/`zh-tw`,
//!   `pt-br` kept, every other region collapsed to its language subtag).
//! - `ResolveLanguage(<Configured>) -> String`: applies `NormalizeLanguage` to
//!   the configured `locale` (when non-empty), else the environment chain, else
//!   `en`; shared by `GetLanguage`, the sandbox configuration and the
//!   `VSCodeAPI/env/language` tile.
//! - `ResolveURIScheme() -> String`: resolves and validates the product URI
//!   scheme, shared by `GetURIScheme`, the sandbox/extension-host init data and
//!   the `VSCodeAPI/env/uriScheme` tile.
//! - `GetClipboard`: reads text through `arboard`; a clipboard failure is
//!   `UserInterfaceInteraction`.
//! - `GetShell`: the shell path resolved by `ResolveTerminalProfiles` (the
//!   default terminal profile), never `None` when a platform fallback exists.
//! - `ResolveTerminalProfiles(<Environment>) -> (ResolvedProfile,
//!   ResolvedProfile)`: reads `terminal.integrated.shell.<platform>`,
//!   `terminal.integrated.defaultProfile.<platform>`,
//!   `terminal.integrated.profiles.<platform>` and
//!   `terminal.integrated.automationProfile.<platform>` from the effective
//!   configuration (platform-suffixed key first, then the unsuffixed key) and
//!   resolves the default and automation profiles through
//!   `Environment::Terminal` (platform defaults: `pwsh` -> `powershell` ->
//!   `cmd`/`%COMSPEC%` on Windows; `$SHELL` -> `bash` -> `zsh` -> `fish` ->
//!   `sh` elsewhere).
//! - `IsTelemetryEnabled`: reads `telemetry.telemetryLevel` (absent/`off` ->
//!   false, any other level -> true) from the same effective configuration, so
//!   multi-root workspaceFolder and memory settings apply.
//! - `GetRemoteName`: the remote name derived by
//!   `Environment::Workspace::RemoteAuthority::Name` from the host's remote
//!   authority (the prefix before the first `+`, upstream `getRemoteName`);
//!   `None` when not remote. The one reader of `VSCODE_REMOTE_NAME` is
//!   `RemoteAuthority::Authority`, not this provider.
//! - `GetUIKind`: `Desktop`; `GetLogLevel`: `$RUST_LOG` parsed into the
//!   `LogLevel` enum, defaulting to `Info`.
//! - `OpenExternal`: opens `URI` through the `open` crate and returns `true`;
//!   when `Options` carries `allowTunneling: true` the URI is first resolved
//!   through `AsExternalURI`, so a remote loopback URI opens its tunnel local
//!   address instead of the remote-only port; a tunnel-resolution failure is
//!   logged and the original URI is opened.
//! - `AsExternalURI`: delegates to
//!   `GenericRequest::Providers::AsExternalURI::ResolveWithTunnel`: a loopback
//!   URI is rewritten to an existing tunnel entry's local address, a remote
//!   loopback URI with no matching tunnel opens one on demand through
//!   `tunnel.forwardPort` when the tunnel provider is active, and a non-remote
//!   loopback URI (no remote authority, no tunnel provider) is returned
//!   unchanged. A tunnel refusal or provider failure maps to
//!   `ExternalServiceError { ServiceName: "Tunnel" }` with the
//!   `TunnelUnavailable`/`TunnelAddressInvalid`/`TunnelProviderError` reason.
//! - `OnDidChangeShell`, `OnDidChangeTelemetryEnabled`, `OnDidChangeLogLevel`
//!   and `OnDidChangeRemoteName` record their `ListenerHandle` through
//!   `SubscriptionProvider` under the matching `env.*` channel.
//! - `TelemetryLevelOf`, `TelemetryInitPayload`, `TelemetryLevelPayload` and
//!   `SendTelemetryLevelChanged` project the real `telemetry.telemetryLevel`
//!   (or legacy `telemetry.enableTelemetry`) configuration into the vanilla
//!   `TelemetryLevel` enum for the ext host's `ExtHostTelemetry`:
//!   `off`/absent/legacy-false -> 0, `crash` -> 1, `error` -> 2, `all`/
//!   legacy-true -> 3. The ext host is initialized at Cocoon connect and
//!   updated when the setting changes.
//!
//! ## Limits
//!
//! - Machine and session identifiers are process-local; the machine id is a
//!   non-cryptographic hash and the session id is not persisted.
//! - `OpenExternal` reads only `allowTunneling` from `Options` (default
//!   `false`; other option fields are ignored) and waits for the OS opener;
//!   `AsExternalURI` only rewrites loopback hosts and ports (it does not map a
//!   remote authority to a different external host) and does not close an
//!   on-demand tunnel when the URI is no longer used.
//! - The `OnDidChange*` methods record listener handles in the reserved
//!   `SubscriptionProvider` registry (bookkeeping only, no delivery); no
//!   dedicated Sky channel exists for environment changes.
//! - `TelemetryLevelOf` reports the configured level, not an OS/enterprise
//!   policy or remote restriction; Land has no product telemetry service to
//!   further gate it.
//! - The synchronous `TelemetryLevelOf`/`TelemetryInitPayload` projection reads
//!   the merged `GlobalConfiguration` (defaults + user + workspace, the
//!   single-folder settings file and the memory layer), so it does not apply
//!   multi-root workspaceFolder layers; the asynchronous environment reads and
//!   `mountain_get_configuration` do.
//! - `ResolveTerminalProfiles` reads only `terminal.integrated.*`; shell
//!   candidates are probed on the filesystem (`PATH`/`PATHEXT`) without being
//!   executed, and a configured profile `path` is not checked for existence.
//! - `NormalizeLanguage` collapses non-Chinese regional variants to the
//!   language subtag and does not check installed language packs.

#[async_trait]
impl Common::Environment::Values::EnvironmentValues for MountainEnvironment {
	/// Returns a stable digest of the host machine name.
	async fn GetMachineID(&self) -> Result<String, Error_Common::ErrorCommon> {
		let Host = Hosted::Environment::Read::String("COMPUTERNAME")
			.or_else(|| Hosted::Environment::Read::String("HOSTNAME"))
			.unwrap_or_else(|| "land".to_string());

		let mut Hasher = DefaultHasher::new();

		Host.hash(&mut Hasher);

		Ok(format!("{:016x}", Hasher.finish()))
	}

	/// Returns the process-lifetime session identifier.
	async fn GetSessionID(&self) -> Result<String, Error_Common::ErrorCommon> {
		Ok(SessionIdentifier::Const
			.get_or_init(Hosted::Identity::UUID::Mint)
			.clone())
	}

	/// Returns the UI language identifier.
	async fn GetLanguage(&self) -> Result<String, Error_Common::ErrorCommon> {
		let Configured = ConfigurationLookup::Fn(self, "locale")
			.await
			.and_then(|Each| Each.as_str().map(str::to_string));

		Ok(ResolveLanguage::Fn(Configured.as_deref()))
	}

	/// Returns the application name.
	async fn GetAppName(&self) -> Result<String, Error_Common::ErrorCommon> {
		Ok(self.ApplicationHandle.package_info().name.clone())
	}

	/// Returns the application resource root path.
	async fn GetAppRoot(&self) -> Result<String, Error_Common::ErrorCommon> {
		if let Ok(ResourceDirectory) =
			self.ApplicationHandle.path().resource_dir()
		{
			return Ok(ResourceDirectory.to_string_lossy().to_string());
		}

		if let Ok(Executable) = std::env::current_exe() {
			if let Some(Parent) = Executable.parent() {
				return Ok(Parent.to_string_lossy().to_string());
			}
		}

		Ok(String::new())
	}

	/// Returns the application host identifier.
	async fn GetAppHost(&self) -> Result<String, Error_Common::ErrorCommon> {
		Ok("desktop".to_string())
	}

	/// Returns the application URI scheme.
	async fn GetURIScheme(&self) -> Result<String, Error_Common::ErrorCommon> {
		Ok(ResolveURIScheme::Fn())
	}

	/// Returns the clipboard's current text.
	async fn GetClipboard(&self) -> Result<String, Error_Common::ErrorCommon> {
		crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Read_Text()
			.map_err(|Reason| Error_Common::ErrorCommon::UserInterfaceInteraction { Reason })
	}

	/// Returns the default shell path, or `None` when unknown.
	async fn GetShell(
		&self,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		let (DefaultProfile, _) = ResolveTerminalProfiles::Fn(self).await;

		if DefaultProfile.Path.is_empty() {
			Ok(None)
		} else {
			Ok(Some(DefaultProfile.Path))
		}
	}

	/// Reports whether telemetry is enabled by configuration.
	async fn IsTelemetryEnabled(
		&self,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let Level = ConfigurationLookup::Fn(self, "telemetry.telemetryLevel")
			.await
			.and_then(|Each| Each.as_str().map(str::to_string));

		Ok(match Level.as_deref() {
			Some("off") | None => false,

			Some(_) => true,
		})
	}

	/// Returns the remote name derived from the host's remote authority, or
	/// `None` when not remote.
	async fn GetRemoteName(
		&self,
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		Ok(crate::Environment::Workspace::RemoteAuthority::Name::Fn())
	}

	/// Returns the UI kind (`Desktop`).
	async fn GetUIKind(&self) -> Result<UIKind, Error_Common::ErrorCommon> {
		Ok(UIKind::Desktop)
	}

	/// Returns the current log level parsed from `RUST_LOG`.
	async fn GetLogLevel(&self) -> Result<LogLevel, Error_Common::ErrorCommon> {
		let Configured = Hosted::Environment::Read::String("RUST_LOG")
			.unwrap_or_default()
			.to_lowercase();

		Ok(if Configured.contains("trace") {
			LogLevel::Trace
		} else if Configured.contains("debug") {
			LogLevel::Debug
		} else if Configured.contains("warn") {
			LogLevel::Warning
		} else if Configured.contains("error") {
			LogLevel::Error
		} else if Configured.contains("off") {
			LogLevel::Off
		} else {
			LogLevel::Info
		})
	}

	/// Opens `URI` through the OS default handler.
	async fn OpenExternal(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let AllowTunneling = Options
			.as_ref()
			.and_then(|Each| {
				Each.get("allowTunneling")
					.or_else(|| Each.get("AllowTunneling"))
			})
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Target = match AllowTunneling {
				true => {
					match Common::Environment::Values::EnvironmentValues::AsExternalURI(
						self,

						URI.clone(),
					)
					.await
					{
						Ok(Resolved) => Resolved,

						Err(Error) => {
							dev_log!(
								"lifecycle",

								"warn: [EnvironmentProvider] OpenExternal tunnel \
						 resolution failed for '{}': {}; opening the original URI",
								URI,

								Error
							);

							URI
						},
					}
				},

				false => URI,
			};

		crate::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_And_Wait::Fn(
			Target.as_str(),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::ExternalServiceError {
				ServiceName:"open".to_string(),
				Description:Error,
			}
		})?;

		Ok(true)
	}

	/// Resolves `URI` through the shared tunnel/remote authority resolver,
	/// opening a tunnel on demand when a remote loopback URI has none.
	async fn AsExternalURI(
		&self,

		URI: Url,
	) -> Result<Url, Error_Common::ErrorCommon> {
		match crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::ResolveWithTunnel::Fn(
			&URI, self,
		)
		.await
		{
			Ok(Resolved) => Ok(Resolved),

			Err(Reason) => Err(Error_Common::ErrorCommon::ExternalServiceError {
				ServiceName:"Tunnel".to_string(),

				Description:format!("asExternalUri: {}", Reason),
			}),
		}
	}

	/// Subscribes to shell changes.
	async fn OnDidChangeShell(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"env.onDidChangeShell",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to telemetry-enabled changes.
	async fn OnDidChangeTelemetryEnabled(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"env.onDidChangeTelemetryEnabled",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to log-level changes.
	async fn OnDidChangeLogLevel(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"env.onDidChangeLogLevel",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to remote-name changes.
	async fn OnDidChangeRemoteName(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"env.onDidChangeRemoteName",
			ListenerHandle,
		);

		Ok(())
	}
}

#[path = "EnvironmentProvider/Configuration.rs"]
pub mod Configuration;

#[path = "EnvironmentProvider/Identity.rs"]
pub mod Identity;

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use Common::{
	Environment::Values::DTO::{
		LogLevel::DTOLogLevel as LogLevel,
		UIKind::DTOUIKind as UIKind,
	},
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;
pub use Configuration::*;
pub use Identity::*;

use super::{MountainEnvironment, SubscriptionProvider};
use crate::{Environment::Terminal, dev_log};
