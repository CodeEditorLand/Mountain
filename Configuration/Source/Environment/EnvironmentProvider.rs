//! # LibraryMountain::Environment::EnvironmentProvider: `Environment::Values::Trait` over host state
//!
//! ## Contract
//!
//! - `GetMachineID`: stable 16-hex-digit digest of the host machine name.
//! - `GetSessionID`: process-lifetime UUID stored in a `OnceLock`.
//! - `GetLanguage`: resolves the UI language: reads the `locale` configuration
//!   value from the effective configuration for a resource-less read (defaults
//!   < user < workspace < workspaceFolder layers < memory), then
//!   `VSCODE_NLS_CONFIG` (`resolvedLanguage`/`userLocale`/`locale`), `VSLANG`,
//!   `LC_ALL` and `LANG`, normalized to the VS Code language-pack spelling
//!   (`de_DE.UTF-8` -> `de`, `zh_CN.UTF-8` -> `zh-cn`), defaulting to `en`.
//! - `GetAppName`/`GetAppRoot`/`GetAppHost`: package name, Tauri resource
//!   directory (or the executable directory) and `"desktop"`.
//! - `GetUriScheme`: resolves `ProductUrlProtocol` (runtime env over the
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
//! - `ResolveUriScheme() -> String`: resolves and validates the product URI
//!   scheme, shared by `GetUriScheme`, the sandbox/extension-host init data and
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
//!   false, any other level -> true) from the same effective configuration,
//!   so multi-root workspaceFolder and memory settings apply.
//! - `GetRemoteName`: `$VSCODE_REMOTE_NAME`; `None` when not remote.
//! - `GetUiKind`: `Desktop`; `GetLogLevel`: `$RUST_LOG` parsed into the
//!   `LogLevel` enum, defaulting to `Info`.
//! - `OpenExternal`: opens `URI` through the `open` crate and returns `true`.
//! - `AsExternalUri`: delegates to
//!   `GenericRequest::Providers::AsExternalUri::ResolveWithTunnel`: a loopback
//!   URI is rewritten to an existing tunnel entry's local address, a remote
//!   loopback URI with no matching tunnel opens one on demand through
//!   `tunnel.forwardPort` when the tunnel provider is active, and a
//!   non-remote loopback URI (no `VSCODE_REMOTE_NAME`, no tunnel provider) is
//!   returned unchanged. A tunnel refusal or provider failure maps to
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
//! - `OpenExternal` waits for the OS opener; `AsExternalUri` only rewrites
//!   loopback hosts and ports (it does not map a remote authority to a
//!   different external host) and does not close an on-demand tunnel when the
//!   URI is no longer used.
//! - The `OnDidChange*` methods record listener handles in the reserved
//!   `SubscriptionProvider` registry (bookkeeping only, no delivery); no
//!   dedicated Sky channel exists for environment changes.
//! - `TelemetryLevelOf` reports the configured level, not an OS/enterprise
//!   policy or remote restriction; Land has no product telemetry service to
//!   further gate it.
//! - The synchronous `TelemetryLevelOf`/`TelemetryInitPayload` projection
//!   reads the merged `GlobalConfiguration` (defaults + user + workspace, the
//!   single-folder settings file and the memory layer), so it does not apply
//!   multi-root workspaceFolder layers; the asynchronous environment reads and
//!   `mountain_get_configuration` do.
//! - `ResolveTerminalProfiles` reads only `terminal.integrated.*`; shell
//!   candidates are probed on the filesystem (`PATH`/`PATHEXT`) without being
//!   executed, and a configured profile `path` is not checked for existence.
//! - `NormalizeLanguage` collapses non-Chinese regional variants to the language
//!   subtag and does not check installed language packs; `ResolveLanguage` does
//!   not consult `LC_MESSAGES`.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	sync::OnceLock,
};

use Common::{
	Environment::Values::DTO::{LogLevel, UiKind},
	Error::Common as Error_Common,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Manager;
use url::Url;

use super::{MountainEnvironment, SubscriptionProvider};
use crate::Environment::Terminal;

/// Process-lifetime session identifier.
static SessionIdentifier:OnceLock<String> = OnceLock::new();

/// Looks `Key` up as a dot path in `Root`; `Null` counts as absent.
fn LookupDottedValue(Root:&Value, Key:&str) -> Option<Value> {
	let mut Current = Root;

	for Segment in Key.split('.') {
		Current = Current.get(Segment)?;
	}

	if Current.is_null() {
		None
	} else {
		Some(Current.clone())
	}
}

/// Looks `Key` up as a dot path in the effective configuration for a
/// resource-less read: defaults + user + workspace, every open folder's
/// `.vscode/settings.json` in index order, and the in-memory `Memory` layer
/// (which wins over the disk scopes).
async fn ConfigurationLookup(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<Value> {
	let Effective = crate::Environment::ConfigurationProvider::Loading::EffectiveConfigurationForRead(
		Environment,
		None,
	)
	.await
	.ok()?;

	LookupDottedValue(&Effective, Key)
}

/// Synchronous lookup in the merged `GlobalConfiguration` (defaults + user +
/// workspace + single-folder settings + memory). Multi-root workspaceFolder
/// layers are not applied because this projection cannot await folder reads;
/// used only by the synchronous telemetry-level helpers.
fn ConfigurationLookupSync(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<Value> {
	let Global = Environment
		.ApplicationState
		.Configuration
		.GetGlobalConfiguration();

	LookupDottedValue(&Global, Key)
}

/// Reads a non-empty string configuration value.
async fn ConfigurationText(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<String> {
	ConfigurationLookup(Environment, Key)
		.await
		.and_then(|Each| Each.as_str().map(str::to_string))
		.filter(|Each| !Each.is_empty())
}

/// Reads a string-array configuration value.
async fn ConfigurationTextArray(
	Environment:&MountainEnvironment,

	Key:&str,
) -> Option<Vec<String>> {
	ConfigurationLookup(Environment, Key).await.and_then(|Each| {
		Each.as_array().map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
	})
}

/// Normalizes one locale identifier to the VS Code language-pack spelling used
/// by `ExtHostInitData.environment.appLanguage`: strips the POSIX encoding and
/// modifier (`de_DE.UTF-8@euro` -> `de`), lowercases, maps `_` to `-`,
/// treats `C`/`POSIX`/empty as `en`, collapses English variants to `en`, maps
/// Chinese variants to `zh-cn`/`zh-tw`, keeps `pt-br`, and otherwise keeps
/// only the language subtag (`de-de` -> `de`).
pub fn NormalizeLanguage(Raw:&str) -> String {
	let Trimmed = Raw.trim();

	let WithoutEncoding = Trimmed.split('.').next().unwrap_or(Trimmed);

	let WithoutModifier = WithoutEncoding
		.split('@')
		.next()
		.unwrap_or(WithoutEncoding);

	let Normalized = WithoutModifier.replace('_', "-").to_ascii_lowercase();

	if Normalized.is_empty() || Normalized == "c" || Normalized == "posix" {
		return "en".to_string();
	}

	if Normalized == "en" || Normalized.starts_with("en-") {
		return "en".to_string();
	}

	if Normalized == "zh" || Normalized.starts_with("zh-") {
		if Normalized.contains("hant")
			|| Normalized.ends_with("-tw")
			|| Normalized.ends_with("-hk")
			|| Normalized.ends_with("-mo")
		{
			return "zh-tw".to_string();
		}

		return "zh-cn".to_string();
	}

	if Normalized == "pt-br" {
		return "pt-br".to_string();
	}

	Normalized
		.split('-')
		.next()
		.unwrap_or("en")
		.to_string()
}

/// Resolves the UI language: an explicit configured `locale` wins, then
/// `VSCODE_NLS_CONFIG` (`resolvedLanguage`, `userLocale`, `locale`), then
/// `VSLANG`, `LC_ALL` and `LANG`; every candidate is normalized through
/// `NormalizeLanguage`, and the fallback is `en`.
pub fn ResolveLanguage(Configured:Option<&str>) -> String {
	if let Some(Locale) = Configured {
		if !Locale.trim().is_empty() {
			return NormalizeLanguage(Locale);
		}
	}

	if let Ok(Config) = std::env::var("VSCODE_NLS_CONFIG") {
		if let Ok(Parsed) = serde_json::from_str::<Value>(&Config) {
			for Key in ["resolvedLanguage", "userLocale", "locale"] {
				if let Some(Locale) = Parsed.get(Key).and_then(Value::as_str) {
					if !Locale.trim().is_empty() {
						return NormalizeLanguage(Locale);
					}
				}
			}
		}
	}

	for Key in ["VSLANG", "LC_ALL", "LANG"] {
		if let Ok(Raw) = std::env::var(Key) {
			if !Raw.trim().is_empty() {
				return NormalizeLanguage(&Raw);
			}
		}
	}

	"en".to_string()
}

/// Whether `Value` is a valid RFC 3986 URI scheme name: an ASCII letter
/// followed by letters, digits, `+`, `-` or `.`.
fn IsScheme(Value:&str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}

/// Resolves the product URI scheme from `ProductUrlProtocol` (runtime env
/// overrides the generated environment table), lowercased and validated,
/// falling back to `fiddee`.
pub fn ResolveUriScheme() -> String {
	let Candidate = crate::LandFixTier::Resolve("ProductUrlProtocol")
		.unwrap_or_else(|| "fiddee".to_string());

	let Normalized = Candidate.trim().to_ascii_lowercase();

	if IsScheme(&Normalized) {
		Normalized
	} else {
		"fiddee".to_string()
	}
}

/// Resolves the default and automation terminal profiles from the
/// `terminal.integrated.*` configuration and platform defaults.
///
/// The platform-suffixed key (`windows`, `osx`, `linux`) is preferred; the
/// unsuffixed key is consulted when it is absent. The legacy
/// `terminal.integrated.shell` wins over `terminal.integrated.defaultProfile`,
/// matching the upstream deprecation order.
pub async fn ResolveTerminalProfiles(
	Environment:&MountainEnvironment,
) -> (Terminal::ResolvedProfile, Terminal::ResolvedProfile) {
	let Platform = Terminal::PlatformKey();

	let Suffix = format!(".{}", Platform);

	let LegacyShell = match ConfigurationText(
		Environment,
		&format!("terminal.integrated.shell{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => ConfigurationText(Environment, "terminal.integrated.shell").await,
	};

	let LegacyShellArgs = match ConfigurationTextArray(
		Environment,
		&format!("terminal.integrated.shellArgs{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationTextArray(
				Environment,
				"terminal.integrated.shellArgs",
			)
			.await
		},
	};

	let DefaultProfileName = match ConfigurationText(
		Environment,
		&format!("terminal.integrated.defaultProfile{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationText(
				Environment,
				"terminal.integrated.defaultProfile",
			)
			.await
		},
	};

	let Profiles = match ConfigurationLookup(
		Environment,
		&format!("terminal.integrated.profiles{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationLookup(
				Environment,
				"terminal.integrated.profiles",
			)
			.await
		},
	};

	let Automation = match ConfigurationLookup(
		Environment,
		&format!("terminal.integrated.automationProfile{}", Suffix),
	)
	.await
	{
		Some(Each) => Some(Each),

		None => {
			ConfigurationLookup(
				Environment,
				"terminal.integrated.automationProfile",
			)
			.await
		},
	};

	let DefaultProfile = Terminal::ResolveDefaultProfile(
		Platform,
		LegacyShell.as_deref(),
		LegacyShellArgs.as_deref(),
		DefaultProfileName.as_deref(),
		Profiles.as_ref(),
	);

	let AutomationProfile =
		Terminal::ResolveAutomationProfile(Automation.as_ref(), &DefaultProfile);

	(DefaultProfile, AutomationProfile)
}

#[async_trait]
impl Common::Environment::Values::Trait for MountainEnvironment {
	/// Returns a stable digest of the host machine name.
	async fn GetMachineID(&self) -> Result<String, Error_Common::Enum> {
		let Host = std::env::var("COMPUTERNAME")
			.or_else(|_| std::env::var("HOSTNAME"))
			.unwrap_or_else(|_| "land".to_string());

		let mut Hasher = DefaultHasher::new();

		Host.hash(&mut Hasher);

		Ok(format!("{:016x}", Hasher.finish()))
	}

	/// Returns the process-lifetime session identifier.
	async fn GetSessionID(&self) -> Result<String, Error_Common::Enum> {
		Ok(SessionIdentifier
			.get_or_init(|| uuid::Uuid::new_v4().to_string())
			.clone())
	}

	/// Returns the UI language identifier.
	async fn GetLanguage(&self) -> Result<String, Error_Common::Enum> {
		let Configured = ConfigurationLookup(self, "locale")
			.await
			.and_then(|Each| Each.as_str().map(str::to_string));

		Ok(ResolveLanguage(Configured.as_deref()))
	}

	/// Returns the application name.
	async fn GetAppName(&self) -> Result<String, Error_Common::Enum> {
		Ok(self.ApplicationHandle.package_info().name.clone())
	}

	/// Returns the application resource root path.
	async fn GetAppRoot(&self) -> Result<String, Error_Common::Enum> {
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
	async fn GetAppHost(&self) -> Result<String, Error_Common::Enum> {
		Ok("desktop".to_string())
	}

	/// Returns the application URI scheme.
	async fn GetUriScheme(&self) -> Result<String, Error_Common::Enum> {
		Ok(ResolveUriScheme())
	}

	/// Returns the clipboard's current text.
	async fn GetClipboard(&self) -> Result<String, Error_Common::Enum> {
		let mut Clipboard = arboard::Clipboard::new().map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Clipboard unavailable: {}", Error),
			}
		})?;

		Clipboard.get_text().map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Clipboard read failed: {}", Error),
			}
		})
	}

	/// Returns the default shell path, or `None` when unknown.
	async fn GetShell(&self) -> Result<Option<String>, Error_Common::Enum> {
		let (DefaultProfile, _) = ResolveTerminalProfiles(self).await;

		if DefaultProfile.Path.is_empty() {
			Ok(None)
		} else {
			Ok(Some(DefaultProfile.Path))
		}
	}

	/// Reports whether telemetry is enabled by configuration.
	async fn IsTelemetryEnabled(&self) -> Result<bool, Error_Common::Enum> {
		let Level = ConfigurationLookup(self, "telemetry.telemetryLevel")
			.await
			.and_then(|Each| Each.as_str().map(str::to_string));

		Ok(match Level.as_deref() {
			Some("off") | None => false,

			Some(_) => true,
		})
	}

	/// Returns the remote name, or `None` when not remote.
	async fn GetRemoteName(&self) -> Result<Option<String>, Error_Common::Enum> {
		Ok(std::env::var("VSCODE_REMOTE_NAME")
			.ok()
			.filter(|Value| !Value.is_empty()))
	}

	/// Returns the UI kind (`Desktop`).
	async fn GetUiKind(&self) -> Result<UiKind, Error_Common::Enum> {
		Ok(UiKind::Desktop)
	}

	/// Returns the current log level parsed from `RUST_LOG`.
	async fn GetLogLevel(&self) -> Result<LogLevel, Error_Common::Enum> {
		let Configured =
			std::env::var("RUST_LOG").unwrap_or_default().to_lowercase();

		let Level = if Configured.contains("trace") {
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
		};

		Ok(Level)
	}

	/// Opens `URI` through the OS default handler.
	async fn OpenExternal(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<bool, Error_Common::Enum> {
		let _ = Options;

		open::that(URI.as_str()).map_err(|Error| {
			Error_Common::Enum::ExternalServiceError {
				ServiceName:"open".to_string(),
				Description:Error.to_string(),
			}
		})?;

		Ok(true)
	}

	/// Resolves `URI` through the shared tunnel/remote authority resolver,
	/// opening a tunnel on demand when a remote loopback URI has none.
	async fn AsExternalUri(
		&self,

		URI:Url,
	) -> Result<Url, Error_Common::Enum> {
		match crate::RPC::CocoonService::GenericRequest::Providers::AsExternalUri::ResolveWithTunnel(
			&URI, self,
		)
		.await
		{
			Ok(Resolved) => Ok(Resolved),

			Err(Reason) => Err(Error_Common::Enum::ExternalServiceError {
				ServiceName:"Tunnel".to_string(),

				Description:format!("asExternalUri: {}", Reason),
			}),
		}
	}

	/// Subscribes to shell changes.
	async fn OnDidChangeShell(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe("env.onDidChangeShell", ListenerHandle);

		Ok(())
	}

	/// Subscribes to telemetry-enabled changes.
	async fn OnDidChangeTelemetryEnabled(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"env.onDidChangeTelemetryEnabled",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to log-level changes.
	async fn OnDidChangeLogLevel(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"env.onDidChangeLogLevel",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to remote-name changes.
	async fn OnDidChangeRemoteName(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"env.onDidChangeRemoteName",
			ListenerHandle,
		);

		Ok(())
	}
}

/// Projects the configured telemetry setting into the vanilla
/// `TelemetryLevel` enum (0 none, 1 crash, 2 error, 3 usage/all).
pub fn TelemetryLevelOf(Environment:&MountainEnvironment) -> u64 {
	if let Some(Level) = ConfigurationLookupSync(Environment, "telemetry.telemetryLevel")
		.and_then(|Each| Each.as_str().map(str::to_lowercase))
	{
		return match Level.as_str() {
			"crash" => 1,

			"error" => 2,

			"all" | "usage" => 3,

			_ => 0,
		};
	}

	if let Some(Enabled) = ConfigurationLookupSync(Environment, "telemetry.enableTelemetry")
		.and_then(|Each| Each.as_bool())
	{
		return if Enabled { 3 } else { 0 };
	}

	0
}

/// Builds the `ExtHostTelemetry$initializeTelemetryLevel` payload.
pub fn TelemetryInitPayload(Environment:&MountainEnvironment) -> Value {
	serde_json::json!({
		"level": TelemetryLevelOf(Environment),
		"productConfig": { "error": true, "usage": true },
		"supportsTelemetry": true,
	})
}

/// Builds the `ExtHostTelemetry$onDidChangeTelemetryLevel` payload.
pub fn TelemetryLevelPayload(Environment:&MountainEnvironment) -> Value {
	serde_json::json!({ "level": TelemetryLevelOf(Environment) })
}

/// Sends `ExtHostTelemetry$onDidChangeTelemetryLevel` after the telemetry
/// setting changed. Send failures are logged and swallowed.
pub async fn SendTelemetryLevelChanged(Environment:&MountainEnvironment) {
	let Payload = TelemetryLevelPayload(Environment);

	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostTelemetry$onDidChangeTelemetryLevel".to_string(),
		Payload,
	)
	.await
	{
		crate::dev_log!(
			"config",
			"warn: [EnvironmentProvider] telemetry level notify failed: {:?}",
			Error
		);
	}
}
