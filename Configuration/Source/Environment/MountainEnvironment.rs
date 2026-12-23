//! # LibraryMountain::Environment::MountainEnvironment: dependency-injection container for Mountain
//!
//! ## Contract
//!
//! - `MountainEnvironment` holds `ApplicationHandle`, `ApplicationState` and,
//!   with `AirIntegration`, `AirClient`; it implements `Environment::Trait`,
//!   `ExtensionManagement::Trait`, and every provider trait through
//!   `impl_provider!` - including the `Authentication`, `Chat`, `Comments`,
//!   `LanguageModel`, `Localization`, `Tasks` and `Window` barrel traits whose
//!   defaults the provider modules override with host state.
//! - `Decoration::Trait`, `UriHandler::Trait`, `Progress::Trait` and
//!   `Terminal::ShellIntegration::Trait` are implemented in
//!   `Environment/OrphanProvider.rs` and registered through `impl_provider!`
//!   alongside the other providers; their state lives in the existing
//!   provider/decorations/URI-opener/terminal registries or process-local maps
//!   owned by that module.
//! - `Create(<ApplicationHandle>, <ApplicationState>) -> Self`: builds the
//!   environment with `AirClient: None`; `CreateWithAir` (`AirIntegration`)
//!   accepts an optional client and `SetAirClient` replaces it.
//! - `IsAirAvailable() -> bool`: runs the Air `HealthCheck` RPC on a cloned
//!   client with a 2 s timeout; `false` when no client is attached, the RPC
//!   fails, or it times out; always `false` without `AirIntegration`.
//! - `ScanForExtensions() -> Result<(), Error_Common::Enum>`: scans every
//!   `ExtensionScanPaths` entry for direct child `<dir>/package.json` files,
//!   replaces `ScannedExtensions` with the parsed DTOs keyed by
//!   `Identifier.value` (falling back to `Name`), and skips empty keys.
//! - `GetExtensions() -> Result<Vec<Value>, Error_Common::Enum>` /
//!   `GetExtension(<ID>) -> Result<Option<Value>, Error_Common::Enum>`: read
//!   the scanned map; `GetExtension` rebuilds the JSON object field by field.
//! - `GetAllExtensions(<IncludeDisabled>)`: serializes each scanned DTO,
//!   shallow-merges persisted `Enablement::Metadata` and process-local metadata
//!   overrides, and omits an extension that is in
//!   `ExtensionManagement::Enablement::Disabled` or carries `enabled: false`
//!   unless `IncludeDisabled` is true.
//! - `GetExtensionManifest(<ID>)`: reads the installed `package.json` from
//!   `ExtensionLocation` when readable (adding the canonical
//!   `extensionLocation` URL), falls back to the serialized scanned DTO, and
//!   merges persisted `Enablement::Metadata` and process-local metadata
//!   overrides.
//! - `ActivateExtension(<ID>)` / `DeactivateExtension(<ID>)` /
//!   `SetExtensionEnabled(<ID>, <Enabled>)`: require a scanned identifier
//!   (`FeatureNotAvailable` otherwise). Activation follows the state machine
//!   `Registered -> Activating -> Activated/Failed -> Deactivated` in
//!   `Feature.MainThread.Services.Extensions`: `ActivateExtension` records
//!   `Activating`, sends the append-only Cocoon `$activate` request with the
//!   real id and `{ startup: false, extensionId: { value: <ID> },
//!   activationEvent: "*" }`, then records `Activated` on a `true` reply or
//!   `Failed` with `error`/`failedAt` on a `false`, error or unexpected reply;
//!   `DeactivateExtension` records `Deactivated` (there is no `$deactivate` RPC
//!   on `ExtHostExtensionServiceShape`). `SetExtensionEnabled` persists the
//!   global disabled list through `ExtensionManagement::Enablement` and syncs
//!   the extension host delta.
//! - `InstallExtension(<ID>, <Version>)` / `UninstallExtension(<ID>)`: delegate
//!   to the shared `extensions:install` / `extensions:uninstall` handlers and
//!   surface their failures as `ExternalServiceError`; an empty identifier or a
//!   handler no-op (`null`) is refused with `InvalidArgument`.
//! - `MUST` treat unreadable or unparseable `package.json` files as skips: they
//!   are logged and do not abort the scan (mechanism: `match` arms).
//! - Refuses a missing scan directory by returning an empty list; a directory
//!   read failure returns `Error_Common::Enum::FileSystemIO` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Only direct subdirectories of each scan path are inspected for
//!   `package.json`.
//! - `GetExtensions` substitutes `Value::Null` for a DTO that fails to
//!   serialise.
//! - `GetExtension` omits optional fields (`Main`, `Browser`, `ModuleType`,
//!   `ActivationEvents`, `Contributes`) when they are `None`.
//! - Per-path scan errors in `ScanForExtensions` are swallowed; no error is
//!   returned when a path fails.
//! - `GetExtensionManifest` falls back to the serialized scanned DTO when the
//!   installed `package.json` is missing, unreadable or not valid JSON; it does
//!   not validate manifest contents.
//! - `SetExtensionEnabled` writes the global disabled list only; workspace
//!   disabled/enabled overrides are left untouched.
//! - `ActivateExtension` / `DeactivateExtension` do not start or stop the
//!   extension-host process. `ActivateExtension` requires a connected
//!   `cocoon-main` sidecar: when `$activate` cannot be delivered it records
//!   `Failed` and returns `IPCError`. An activation error inside the ext host
//!   is reported asynchronously through `$onExtensionActivationError` and may
//!   arrive after the `$activate` reply; the `Activated` transition checks for
//!   an already-recorded `Failed` state, but a later callback can still
//!   overwrite it. `DeactivateExtension` cannot call the ext host's internal
//!   `_deactivate` because `ExtHostExtensionServiceShape` exposes no
//!   `$deactivate` RPC; it records `Deactivated` only, the ext host runs
//!   `_deactivateAll` on termination, and no `SubscriptionProvider` records are
//!   released (the reserved registry has no extension-owner map; Cocoon
//!   disposes its own listeners and Mountain clears the records when the host
//!   is spawned or killed).

use std::sync::Arc;

// Import Air service client when Air integration is enabled
#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::{
	HealthCheckRequest,
	air_service_client::AirServiceClient,
};
use Common::{
	Authentication,
	Chat,
	Command::{Executor, Executor::Trait as _},
	Comments,
	Configuration,
	Configuration::{Inspector::Trait as _, Provider::Trait as _},
	CustomEditor,
	Debug,
	Decoration,
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Document,
	Document::Provider::Trait as _,
	Environment::{self, Requires},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	FileSystem::{self, Reader, Watcher, Writer},
	IPC,
	IPC::Provider::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
	LanguageFeature::Registry,
	LanguageModel,
	Localization,
	Notebook,
	Output,
	Output::Manager::Trait as _,
	Progress,
	Search,
	Search::Trait as _,
	Secret,
	Secret::Provider::Trait as _,
	SourceControlManagement,
	StatusBar,
	StatusBar::Provider::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
	Synchronization,
	Tasks,
	Terminal,
	Terminal::Provider::Trait as _,
	Testing,
	TreeView,
	TreeView::Provider::Trait as _,
	UriHandler,
	UserInterface::{Provider, Provider::Trait as _},
	Webview,
	Webview::Provider::Trait as _,
	Window,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};

use crate::{
	ApplicationState::{
		DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
		State::{
			ApplicationState::ApplicationState,
			FeatureState::ExtensionMetadata,
		},
	},
	dev_log,
};
// Import the macro for generating trait implementations
// Note: Macros annotated with #[macro_export] are available at crate root
use crate::impl_provider;

/// Process-local event subscription registry shared by the default provider
/// implementations.
#[path = "SubscriptionProvider.rs"]
pub mod SubscriptionProvider;

/// `Notebook::Trait` implementation over the notebook feature state.
#[path = "NotebookProvider.rs"]
pub mod NotebookProvider;

/// `Environment::Values::Trait` implementation over host state and OS helpers.
#[path = "EnvironmentProvider.rs"]
pub mod EnvironmentProvider;

/// `Decoration::Trait`, `UriHandler::Trait`, `Progress::Trait` and
/// `Terminal::ShellIntegration::Trait` implementations over host state.
#[path = "OrphanProvider.rs"]
pub mod OrphanProvider;

/// The concrete `Environment` for the Mountain application.
///
/// Dependency injection container with references to the Tauri application
/// handle, the shared application state, and the optional Air service client.
/// Provider trait implementations are generated by `impl_provider!` to enable
/// `Requires<T>` lookups.
#[derive(Clone)]
pub struct MountainEnvironment {
	/// Tauri application handle for window and event management.
	pub ApplicationHandle:AppHandle<Wry>,

	/// Thread-safe shared application state machine.
	pub ApplicationState:Arc<ApplicationState>,

	/// Optional Air gRPC client for cloud-backed services.
	///
	/// Only present when the `AirIntegration` feature is enabled; providers
	/// probe it with `IsAirAvailable` before delegating.
	#[cfg(feature = "AirIntegration")]
	pub AirClient:Option<AirServiceClient<tonic::transport::Channel>>,
}

impl MountainEnvironment {
	/// Constructs a new `MountainEnvironment` without an Air client.
	///
	/// Used when the `AirIntegration` feature is either disabled or the Air
	/// service is not yet available.
	pub fn Create(
		ApplicationHandle:AppHandle<Wry>,

		ApplicationState:Arc<ApplicationState>,
	) -> Self {
		dev_log!("lifecycle", "[MountainEnvironment] New instance created.");

		#[cfg(feature = "AirIntegration")]
		{
			Self { AirClient:None, ApplicationHandle, ApplicationState }
		}

		#[cfg(not(feature = "AirIntegration"))]
		{
			Self { ApplicationHandle, ApplicationState }
		}
	}

	/// Creates a new `MountainEnvironment` with an optional Air gRPC client.
	///
	/// Use this constructor when the Air service is available at startup.
	/// The `AirClient` enables cloud-backed operations such as remote secret
	/// storage and over-the-air updates.
	#[cfg(feature = "AirIntegration")]
	pub fn CreateWithAir(
		ApplicationHandle:AppHandle<Wry>,

		ApplicationState:Arc<ApplicationState>,

		AirClient:Option<AirServiceClient<tonic::transport::Channel>>,
	) -> Self {
		dev_log!(
			"lifecycle",
			"[MountainEnvironment] New instance created with Air client: {}",
			AirClient.is_some()
		);

		Self { AirClient, ApplicationHandle, ApplicationState }
	}

	/// Replaces the Air gRPC client at runtime.
	///
	/// Call this when the Air service becomes available after the environment
	/// was already constructed, or to swap between different Air endpoints.
	/// Providers read the field through `IsAirAvailable` on each call.
	#[cfg(feature = "AirIntegration")]
	pub fn SetAirClient(
		&mut self,

		AirClient:Option<AirServiceClient<tonic::transport::Channel>>,
	) {
		dev_log!(
			"lifecycle",
			"[MountainEnvironment] Air client updated: {}",
			AirClient.is_some()
		);

		self.AirClient = AirClient;
	}

	/// Checks whether the Air service is reachable and healthy.
	///
	/// Calls the Air gRPC `HealthCheck` RPC on a cloned client (tonic
	/// clients are cheap to clone and their methods take `&mut self`) with a
	/// two-second budget. Returns `false` when no client is attached, the RPC
	/// errors, or it times out.
	#[cfg(feature = "AirIntegration")]
	pub async fn IsAirAvailable(&self) -> bool {
		match &self.AirClient {
			Some(AirClient) => {
				let mut Client = AirClient.clone();

				match tokio::time::timeout(
					std::time::Duration::from_secs(2),
					Client.health_check(HealthCheckRequest {}),
				)
				.await
				{
					Ok(Ok(Response)) => {
						let Healthy = Response.into_inner().healthy;

						dev_log!(
							"lifecycle",
							"[MountainEnvironment] Air health check: \
							 healthy={}",
							Healthy
						);

						Healthy
					},

					Ok(Err(Status)) => {
						dev_log!(
							"lifecycle",
							"warn: [MountainEnvironment] Air health check \
							 failed: {}",
							Status
						);

						false
					},

					Err(_) => {
						dev_log!(
							"lifecycle",
							"warn: [MountainEnvironment] Air health check \
							 timed out"
						);

						false
					},
				}
			},

			None => {
				dev_log!(
					"lifecycle",
					"[MountainEnvironment] No Air client configured"
				);

				false
			},
		}
	}

	/// Returns `false` unconditionally when Air integration is disabled.
	#[cfg(not(feature = "AirIntegration"))]
	pub async fn IsAirAvailable(&self) -> bool { false }

	/// Scans a single directory for installed extensions.
	///
	/// Walks each direct subdirectory looking for `package.json`. Parsed
	/// packages are enriched with an `extensionLocation` field containing the
	/// canonical `file://` URL of the directory. Returns all successfully
	/// parsed packages; logs warnings
	/// for per-file read/parse failures without propagating them, while a
	/// directory or entry read failure returns `FileSystemIO`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::FileSystemIO` when the directory or one of
	/// its entries cannot be read.
	async fn ScanExtensionDirectory(
		&self,

		path:&std::path::PathBuf,
	) -> Result<Vec<serde_json::Value>, Error_Common::Enum> {
		use std::fs;

		let mut extensions = Vec::new();

		// Check if directory exists
		if !path.exists() || !path.is_dir() {
			dev_log!(
				"lifecycle",
				"warn: [ExtensionManagementService] Extension directory does \
				 not exist: {:?}",
				path
			);

			return Ok(extensions);
		}

		// Read directory contents
		let entries = fs::read_dir(path).map_err(|error| {
			Error_Common::Enum::FileSystemIO {
				Description:format!(
					"Failed to read extension directory: {}",
					error
				),
				Path:path.clone(),
			}
		})?;

		for entry in entries {
			let entry = entry.map_err(|error| {
				Error_Common::Enum::FileSystemIO {
					Description:format!(
						"Failed to read directory entry: {}",
						error
					),
					Path:path.clone(),
				}
			})?;

			let entry_path = entry.path();

			if entry_path.is_dir() {
				// Look for package.json in the extension directory
				let package_json_path = entry_path.join("package.json");

				if package_json_path.exists() {
					// Canonical `file://` URL string under the camelCase DTO key;
					// the previous PascalCase key was dropped by the DTO's
					// `rename_all = "camelCase"` deserialisation.
					let ExtensionLocation =
						crate::VSCode::base::common::uri::URI::file::URL(
							&entry_path,
						);

					match fs::read_to_string(&package_json_path) {
						Ok(content) => {
							match serde_json::from_str::<Value>(&content) {
								Ok(mut package_json) => {
									// Add extension location information
									match package_json.as_object_mut() {
										Some(obj) => {
											obj.insert(
												"extensionLocation".to_string(),
												Value::String(
													ExtensionLocation,
												),
											);
										},

										None => {},
									}

									extensions.push(package_json);

									dev_log!(
										"lifecycle",
										"[ExtensionManagementService] Found \
										 extension at: {:?}",
										entry_path
									);
								},

								Err(error) => {
									dev_log!(
										"lifecycle",
										"warn: [ExtensionManagementService] \
										 Failed to parse package.json at \
										 {:?}: {}",
										package_json_path,
										error
									);
								},
							}
						},

						Err(error) => {
							dev_log!(
								"lifecycle",
								"warn: [ExtensionManagementService] Failed to \
								 read package.json at {:?}: {}",
								package_json_path,
								error
							);
						},
					}
				}
			}
		}

		Ok(extensions)
	}
}

impl Environment::Trait for MountainEnvironment {}

/// Extension discovery implementation.
#[async_trait]
impl ExtensionManagement::Trait for MountainEnvironment {
	/// Scans registered extension directories, parses package.json files,
	/// and populates `ApplicationState.Extension.ScannedExtensions`.
	/// Errors during individual extension parsing are logged but do not
	/// abort the scan.
	async fn ScanForExtensions(&self) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"lifecycle",
			"[ExtensionManagementService] Scanning for extensions..."
		);

		// Get the extension scan paths from ApplicationState
		let ScanPaths:Vec<std::path::PathBuf> = {
			self.ApplicationState
				.Extension
				.Registry
				.ExtensionScanPaths
				.lock()
				.clone()
		};

		let mut extensions = Vec::new();

		// Scan each extension directory
		for path in ScanPaths {
			match self.ScanExtensionDirectory(&path).await {
				Ok(mut scan_result) => {
					extensions.append(&mut scan_result);
				},

				Err(_) => {},
			}
		}

		// Update ApplicationState with scanned extensions
		let Map = &self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions;

		let mut ExistingKeys = Vec::new();

		let _ = Map.scan::<String, ()>(.., |Key, _| {
			ExistingKeys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in ExistingKeys {
			Map.remove(&Key);
		}

		for Extension in extensions {
			// The scanner returns camelCase JSON (serde rename_all =
			// "camelCase"). Deserialize directly into
			// ExtensionDescriptionStateDTO.
			match serde_json::from_value::<ExtensionDescriptionStateDTO>(
				Extension.clone(),
			) {
				Ok(Dto) => {
					// Use identifier.value or fall back to name
					let Key = M!(Dto.Identifier
						|> Key("value")
						|> Texted
						|> Or(Dto.Name.as_str()))
					.to_string();

					if !Key.is_empty() {
						let _ = Map.insert(Key, Dto);
					}
				},

				Err(Error) => {
					dev_log!(
						"lifecycle",
						"warn: [ExtensionManagementService] Failed to parse \
						 extension '{}': {}",
						M!(Extension |> Key("name") |> Texted |> Or("?")),
						Error
					);
				},
			}
		}

		let mut ExtensionCount = 0usize;

		let _ = Map.scan::<String, ()>(.., |_, _| {
			ExtensionCount += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"lifecycle",
			"[ExtensionManagementService] Found {} extensions",
			ExtensionCount
		);

		Ok(())
	}

	/// Returns all scanned extensions as a JSON array.
	///
	/// Null values in the result indicate extensions that failed to
	/// serialize (these are logged and skipped rather than causing
	/// an error).
	async fn GetExtensions(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		let mut GuardLen = 0usize;

		let mut Extensions:Vec<Value> = Vec::new();

		let _ = (&self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions)
			.scan::<String, ()>(.., |_, ext| {
				GuardLen += 1;

				Extensions
					.push(serde_json::to_value(ext).unwrap_or(Value::Null));

				std::ops::ControlFlow::Continue(())
			});

		dev_log!(
			"lifecycle",
			"[MountainEnvironment] GetExtensions: ScannedExtensions map={} \
			 entries, serialized={} non-null",
			GuardLen,
			Extensions.iter().filter(|v| !v.is_null()).count()
		);

		Ok(Extensions)
	}

	/// Returns a single extension by its identifier as a JSON object.
	///
	/// Reconstructs the JSON from the stored `ExtensionDescriptionStateDTO`.
	/// Returns `Ok(None)` if the extension is not found.
	async fn GetExtension(
		&self,

		id:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		match self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.read(&id, |_, Extension| Extension.clone())
		{
			Some(extension_dto) => {
				// Convert ExtensionDescriptionStateDTO back to JSON Value
				let mut extension_value = serde_json::Map::new();

				extension_value.insert(
					"Identifier".to_string(),
					extension_dto.Identifier.clone(),
				);

				extension_value.insert(
					"Name".to_string(),
					Value::String(extension_dto.Name.clone()),
				);

				extension_value.insert(
					"Version".to_string(),
					Value::String(extension_dto.Version.clone()),
				);

				extension_value.insert(
					"Publisher".to_string(),
					Value::String(extension_dto.Publisher.clone()),
				);

				extension_value.insert(
					"Engines".to_string(),
					extension_dto.Engines.clone(),
				);

				match &extension_dto.Main {
					Some(main) => {
						extension_value.insert(
							"Main".to_string(),
							Value::String(main.clone()),
						);
					},

					None => {},
				}

				match &extension_dto.Browser {
					Some(browser) => {
						extension_value.insert(
							"Browser".to_string(),
							Value::String(browser.clone()),
						);
					},

					None => {},
				}

				match &extension_dto.ModuleType {
					Some(module_type) => {
						extension_value.insert(
							"ModuleType".to_string(),
							Value::String(module_type.clone()),
						);
					},

					None => {},
				}

				extension_value.insert(
					"IsBuiltin".to_string(),
					Value::Bool(extension_dto.IsBuiltin),
				);

				extension_value.insert(
					"IsUnderDevelopment".to_string(),
					Value::Bool(extension_dto.IsUnderDevelopment),
				);

				extension_value.insert(
					"ExtensionLocation".to_string(),
					extension_dto.ExtensionLocation.clone(),
				);

				match &extension_dto.ActivationEvents {
					Some(activation_events) => {
						extension_value.insert(
							"ActivationEvents".to_string(),
							Value::Array({
								let Eliminated:Vec<Value> = activation_events
									.iter()
									.map(|e| Value::String(e.clone()))
									.collect();

								Eliminated
							}),
						);
					},

					None => {},
				}

				match &extension_dto.Contributes {
					Some(contributes) => {
						extension_value.insert(
							"Contributes".to_string(),
							contributes.clone(),
						);
					},

					None => {},
				}

				Ok(Some(Value::Object(extension_value)))
			},

			None => Ok(None),
		}
	}

	/// Returns every scanned extension, optionally including disabled ones.
	///
	/// Persisted `ExtensionManagement::Enablement::Metadata` and process-local
	/// metadata overrides (`enabled`, `pinned`, `preRelease`, ...) are
	/// shallow-merged into each serialized extension; an extension whose
	/// merged metadata says `enabled: false` or whose id is in the persisted
	/// `ExtensionManagement::Enablement::Disabled` set is omitted unless
	/// `IncludeDisabled` is true.
	async fn GetAllExtensions(
		&self,

		IncludeDisabled:bool,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let Extensions:Vec<(String, ExtensionDescriptionStateDTO)> = self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.range_cloned::<String, _>(..)
			.collect();

		let Disabled = crate::ExtensionManagement::Enablement::Disabled(self);

		let PersistedMetadata =
			crate::ExtensionManagement::Enablement::Metadata::All();

		let mut Result = Vec::new();

		for (Key, Extension) in Extensions {
			let mut ExtensionValue =
				serde_json::to_value(&Extension).unwrap_or(Value::Null);

			if let Some(Value::Object(Source)) =
				PersistedMetadata.get(&Key.to_lowercase())
			{
				if let Some(Target) = ExtensionValue.as_object_mut() {
					for (Field, Entry) in Source {
						Target.insert(Field.clone(), Entry.clone());
					}
				}
			}

			if let Some(Metadata) = ExtensionMetadata::Get(&Key) {
				if let (Some(Target), Some(Source)) =
					(ExtensionValue.as_object_mut(), Metadata.as_object())
				{
					for (Field, Entry) in Source {
						Target.insert(Field.clone(), Entry.clone());
					}
				}
			}

			let MetadataEnabled = ExtensionValue
				.get("enabled")
				.and_then(Value::as_bool)
				.unwrap_or(true);

			let DisabledByList =
				Disabled.iter().any(|ID| ID.eq_ignore_ascii_case(&Key));

			if IncludeDisabled || (MetadataEnabled && !DisabledByList) {
				Result.push(ExtensionValue);
			}
		}

		Ok(Result)
	}

	/// Returns the parsed `package.json` manifest for `ExtensionID`, or
	/// `None` when the extension is not scanned.
	///
	/// Reads the installed `package.json` from the extension's
	/// `ExtensionLocation` when it is readable and parseable, and adds the
	/// canonical `extensionLocation` URL; a missing or unreadable file falls
	/// back to the serialized scanned DTO. Process-local metadata overrides
	/// and persisted `ExtensionManagement::Enablement::Metadata` are
	/// shallow-merged into the returned object, matching `GetAllExtensions`.
	async fn GetExtensionManifest(
		&self,

		ExtensionID:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let Extension = match self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.read(&ExtensionID, |_, Extension| Extension.clone())
		{
			Some(Extension) => Extension,

			None => {
				match self
					.ApplicationState
					.Extension
					.ScannedExtensions
					.ScannedExtensions
					.range_cloned::<String, _>(..)
					.into_iter()
					.find(|(Key, _)| Key.eq_ignore_ascii_case(&ExtensionID))
				{
					Some((_, Extension)) => Extension,

					None => return Ok(None),
				}
			},
		};

		let mut Manifest =
			serde_json::to_value(&Extension).unwrap_or(Value::Null);

		if let Some(Location) =
			crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationPath(
				&Extension.ExtensionLocation,
			)

		{
			let PackagePath = Location.join("package.json");

			if let Ok(Content) =
				tokio::fs::read_to_string(&PackagePath).await
			{
				if let Ok(Parsed) = serde_json::from_str::<Value>(&Content) {
					Manifest = Parsed;

					if let Some(Object) = Manifest.as_object_mut() {
						Object.insert(
							"extensionLocation".to_string(),

							Value::String(
								crate::VSCode::base::common::uri::URI::file::URL(
									&Location,
								),
							),
						);
					}
				}
			}
		}

		if let Some(Metadata) =
			crate::ExtensionManagement::Enablement::Metadata::Get(&ExtensionID)
		{
			if let (Some(Target), Some(Source)) =
				(Manifest.as_object_mut(), Metadata.as_object())
			{
				for (Field, Entry) in Source {
					Target.insert(Field.clone(), Entry.clone());
				}
			}
		}

		if let Some(Metadata) = ExtensionMetadata::Get(&ExtensionID) {
			if let (Some(Target), Some(Source)) =
				(Manifest.as_object_mut(), Metadata.as_object())
			{
				for (Field, Entry) in Source {
					Target.insert(Field.clone(), Entry.clone());
				}
			}
		}

		Ok(Some(Manifest))
	}

	/// Activates `ExtensionID` through the extension host's `$activate` route
	/// and records the `Registered -> Activating -> Activated/Failed` state
	/// machine in the extension service registry.
	///
	/// # Errors
	///
	/// Returns `FeatureNotAvailable` when the identifier is not a scanned
	/// extension, and `IPCError` when the extension host does not know the
	/// identifier, returns an unexpected reply, or the `$activate` request
	/// cannot be delivered. The failed state is recorded before returning.
	async fn ActivateExtension(
		&self,

		ExtensionID:String,
	) -> Result<Value, Error_Common::Enum> {
		let Exists = self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.read(&ExtensionID, |_, _| true)
			.unwrap_or(false);

		if !Exists {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"ExtensionManagement::ActivateExtension('{}')",
					ExtensionID
				),
			});
		}

		let Registry =
			&self.ApplicationState.Feature.MainThread.Services.Extensions;

		if !Registry.Contains(&ExtensionID) {
			Registry.Insert(
				ExtensionID.clone(),
				serde_json::json!({
					"extensionId": ExtensionID.clone(),
					"state": "registered",
				}),
			);
		}

		let Reason = serde_json::json!({
			"activationEvent": "*",
			"extensionId": { "value": ExtensionID.clone() },
			"startup": false,
		});

		// Registered -> Activating. Clear any previous failure before the
		// extension-host attempt so a stale error cannot be mistaken for this
		// attempt's outcome.
		Registry.UpdateEntry(&ExtensionID, |Extension| {
			Extension.insert("active".to_string(), serde_json::json!(false));

			Extension.insert(
				"extensionId".to_string(),
				serde_json::json!(ExtensionID.clone()),
			);

			Extension
				.insert("state".to_string(), serde_json::json!("activating"));

			Extension.insert(
				"activateRequestedAt".to_string(),
				serde_json::json!(ActivationNowMillis()),
			);

			Extension.insert("reason".to_string(), Reason.clone());

			Extension.remove("error");

			Extension.remove("failedAt");

			Extension.remove("missingExtensionDependency");
		});

		// `$activate(extensionId, reason)` is the exact-id request on
		// `ExtHostExtensionServiceShape`; it activates this extension (and its
		// dependencies) without fanning out to every extension that shares an
		// activation event. The reply is `true` when the id is in the ext
		// host's `myRegistry` and activation was attempted, `false` when the
		// ext host ignored an unknown id.
		let Outcome = crate::Vine::Client::SendRequest::Fn(
			"cocoon-main",
			"$activate".to_string(),
			serde_json::json!({
				"extensionId": ExtensionID.clone(),
				"reason": Reason,
			}),
			30_000,
		)
		.await;

		let Failure:Option<Value> = match Outcome {
			Ok(Value::Bool(true)) => {
				// An activation failure notification may have been processed
				// before this reply; keep that recorded failure instead of
				// overwriting it with Activated.
				let RecordedFailure =
					Registry.Get(&ExtensionID).and_then(|Entry| {
						match Entry.get("state").and_then(Value::as_str) {
							Some("failed") => {
								Some(
									Entry.get("error").cloned().unwrap_or_else(
										|| {
											serde_json::json!(format!(
												"Extension '{}' failed to activate",
												ExtensionID
											))
										},
									),
								)
							},

							_ => None,
						}
					});

				if let Some(Error) = RecordedFailure {
					Some(Error)
				} else {
					Registry.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert(
							"active".to_string(),
							serde_json::json!(true),
						);

						Extension.insert(
							"state".to_string(),
							serde_json::json!("activated"),
						);

						Extension.insert(
							"activatedAt".to_string(),
							serde_json::json!(ActivationNowMillis()),
						);

						Extension.remove("error");

						Extension.remove("failedAt");

						Extension.remove("missingExtensionDependency");
					});

					None
				}
			},

			Ok(Value::Bool(false)) => {
				Some(serde_json::json!(format!(
					"Extension host does not know extension '{}'",
					ExtensionID
				)))
			},

			Ok(Other) => {
				Some(serde_json::json!(format!(
					"Extension host returned an unexpected $activate reply: {}",
					Other
				)))
			},

			Err(Error) => {
				Some(serde_json::json!(format!(
					"$activate request failed: {}",
					Error
				)))
			},
		};

		if let Some(Error) = Failure {
			Registry.UpdateEntry(&ExtensionID, |Extension| {
				Extension
					.insert("active".to_string(), serde_json::json!(false));

				Extension
					.insert("state".to_string(), serde_json::json!("failed"));

				Extension.insert("error".to_string(), Error.clone());

				Extension.insert(
					"failedAt".to_string(),
					serde_json::json!(ActivationNowMillis()),
				);
			});

			let ReasonText =
				Error.as_str().unwrap_or("activation failed").to_string();

			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"ExtensionManagement::ActivateExtension('{}'): {}",
					ExtensionID, ReasonText
				),
			});
		}

		Ok(serde_json::json!({
			"activated": true,
			"extensionId": ExtensionID,
		}))
	}

	/// Records the `Activated/Failed -> Deactivated` transition for
	/// `ExtensionID` in the extension service registry.
	///
	/// # Errors
	///
	/// Returns `FeatureNotAvailable` when the identifier is not a scanned
	/// extension.
	async fn DeactivateExtension(
		&self,

		ExtensionID:String,
	) -> Result<(), Error_Common::Enum> {
		let Exists = self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.read(&ExtensionID, |_, _| true)
			.unwrap_or(false);

		if !Exists {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"ExtensionManagement::DeactivateExtension('{}')",
					ExtensionID
				),
			});
		}

		let Registry =
			&self.ApplicationState.Feature.MainThread.Services.Extensions;

		if !Registry.Contains(&ExtensionID) {
			Registry.Insert(
				ExtensionID.clone(),
				serde_json::json!({
					"extensionId": ExtensionID.clone(),
					"state": "registered",
				}),
			);
		}

		// `ExtHostExtensionServiceShape` exposes no `$deactivate` RPC: the ext
		// host's `_deactivate(extensionId)` is internal and only
		// `_deactivateAll` runs on termination. The reserved
		// SubscriptionProvider registry has no extension-owner map either, so
		// this records the Mountain-side transition only; Cocoon disposes its
		// listeners and the host-level ClearAll hooks drop the bookkeeping on
		// the next spawn or kill.
		Registry.UpdateEntry(&ExtensionID, |Extension| {
			Extension.insert("active".to_string(), serde_json::json!(false));

			Extension
				.insert("state".to_string(), serde_json::json!("deactivated"));

			Extension.insert(
				"deactivatedAt".to_string(),
				serde_json::json!(ActivationNowMillis()),
			);
		});

		Ok(())
	}

	/// Installs `ExtensionID` (optionally at `Version`) through the shared
	/// `extensions:install` handler.
	///
	/// # Errors
	///
	/// Returns `ExternalServiceError` when the install handler refuses or
	/// fails.
	async fn InstallExtension(
		&self,

		ExtensionID:String,

		Version:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		if ExtensionID.trim().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ExtensionID".into(),
				Reason:"An extension install requires a non-empty identifier"
					.into(),
			});
		}

		let RunTime = self
			.ApplicationHandle
			.state::<Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>>(
			)
			.inner()
			.clone();

		let Args = match Version {
			Some(Version) => {
				vec![serde_json::json!({
					"id": ExtensionID,
					"version": Version,
				})]
			},

			None => vec![serde_json::json!(ExtensionID)],
		};

		let Outcome =
			crate::IPC::WindServiceHandlers::Extension::ExtensionInstall::Fn(
				self.ApplicationHandle.clone(),
				RunTime,
				Args,
			)
			.await
			.map_err(|Error| {
				Error_Common::Enum::ExternalServiceError {
					ServiceName:"extensions:install".to_string(),
					Description:Error,
				}
			})?;

		if Outcome.is_null() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ExtensionID".into(),
				Reason:"extensions:install did not recognise the extension \
				        identifier or VSIX argument"
					.into(),
			});
		}

		Ok(())
	}

	/// Uninstalls `ExtensionID` through the shared `extensions:uninstall`
	/// handler.
	///
	/// # Errors
	///
	/// Returns `ExternalServiceError` when the uninstall handler refuses or
	/// fails.
	async fn UninstallExtension(
		&self,

		ExtensionID:String,
	) -> Result<(), Error_Common::Enum> {
		if ExtensionID.trim().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ExtensionID".into(),
				Reason:"An extension uninstall requires a non-empty identifier"
					.into(),
			});
		}

		let RunTime = self
			.ApplicationHandle
			.state::<Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>>(
			)
			.inner()
			.clone();

		let Outcome =
			crate::IPC::WindServiceHandlers::Extension::ExtensionUninstall::Fn(
				self.ApplicationHandle.clone(),
				RunTime,
				vec![serde_json::json!(ExtensionID)],
			)
			.await
			.map_err(|Error| {
				Error_Common::Enum::ExternalServiceError {
					ServiceName:"extensions:uninstall".to_string(),
					Description:Error,
				}
			})?;

		if Outcome.is_null() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ExtensionID".into(),
				Reason:"extensions:uninstall did not recognise the extension \
				        identifier"
					.into(),
			});
		}

		Ok(())
	}

	/// Enables or disables `ExtensionID` by persisting the global disabled
	/// list through `ExtensionManagement::Enablement` and merging the
	/// process-local `enabled` metadata override.
	///
	/// # Errors
	///
	/// Returns `FeatureNotAvailable` when the identifier is not a scanned
	/// extension.
	async fn SetExtensionEnabled(
		&self,

		ExtensionID:String,

		Enabled:bool,
	) -> Result<(), Error_Common::Enum> {
		let Exists = self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.read(&ExtensionID, |_, _| true)
			.unwrap_or(false);

		if !Exists {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"ExtensionManagement::SetExtensionEnabled('{}')",
					ExtensionID
				),
			});
		}

		let Lower = ExtensionID.to_lowercase();

		let mut Disabled =
			match self.ApplicationState.Configuration.GetGlobalMementoValue(
				crate::Constants::DisabledExtensionsStoragePath,
			) {
				Some(Stored) => {
					crate::ExtensionManagement::Enablement::Parse(&Stored)
				},

				None => Vec::new(),
			};

		if Enabled {
			Disabled.retain(|ID| ID != &Lower);
		} else if !Disabled.iter().any(|ID| ID == &Lower) {
			Disabled.push(Lower);
		}

		crate::ExtensionManagement::Enablement::SetDisabledScoped(
			self, &Disabled, false,
		)
		.await;

		crate::ExtensionManagement::Enablement::Sync(self);

		let mut Metadata = serde_json::Map::new();

		Metadata.insert("enabled".to_string(), Value::Bool(Enabled));

		let _ = ExtensionMetadata::Merge(&ExtensionID, &Metadata);

		Ok(())
	}
}

/// Wall-clock milliseconds used by extension activation state transitions.
fn ActivationNowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

// Capability requirement implementations (DI) - all generated by impl_provider!

// Command and Configuration
impl_provider!(Executor::Trait);

impl_provider!(Configuration::Provider::Trait);

impl_provider!(Configuration::Inspector::Trait);

// Custom Editor and Debug
impl_provider!(CustomEditor::Trait);

impl_provider!(Debug::Trait);

// Document and Diagnostic
impl_provider!(Document::Provider::Trait);

impl_provider!(Diagnostic::Manager::Trait);

// File System
impl_provider!(FileSystem::Provider::Trait);

impl_provider!(Reader::Trait);

impl_provider!(Writer::Trait);

impl_provider!(Watcher::Trait);

// IPC and Keybinding
impl_provider!(IPC::Provider::Trait);

impl_provider!(Keybinding::Trait);

// Language Features and Output
impl_provider!(Registry::Trait);

impl_provider!(Output::Manager::Trait);

// Secret and SCM
impl_provider!(Secret::Provider::Trait);

impl_provider!(SourceControlManagement::Provider::Trait);

// Status Bar and Storage
impl_provider!(StatusBar::Provider::Trait);

impl_provider!(Storage::Provider::Trait);

// Synchronization and Terminal
impl_provider!(Synchronization::Trait);

impl_provider!(Terminal::Provider::Trait);

// Test and Tree View
impl_provider!(Testing::Trait);

impl_provider!(TreeView::Provider::Trait);

// UI and Webview
impl_provider!(Provider::Trait);

impl_provider!(Webview::Provider::Trait);

// Workspace
impl_provider!(Workspace::Provider::Trait);

impl_provider!(Workspace::EditApplier::Trait);

// Extension Management and Search
impl_provider!(ExtensionManagement::Trait);

impl_provider!(Search::Trait);

impl_provider!(Notebook::Trait);

impl_provider!(Environment::Values::Trait);

// Authentication, Chat, Comments, Language Model, Localization, Tasks and
// Window
impl_provider!(Authentication::Trait);

impl_provider!(Chat::Trait);

impl_provider!(Comments::Trait);

impl_provider!(LanguageModel::Trait);

impl_provider!(Localization::Trait);

impl_provider!(Tasks::Trait);

impl_provider!(Window::Trait);

// Decoration, URI handler, progress and terminal shell integration
impl_provider!(Decoration::Trait);

impl_provider!(UriHandler::Trait);

impl_provider!(Progress::Trait);

impl_provider!(Terminal::ShellIntegration::Trait);
