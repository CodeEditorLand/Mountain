//! # LibraryMountain::Environment::Core::MountainEnvironment::Contract::ImplExtensionManagement: leaf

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

		// Read the scan paths through the registry's one getter so both
		// storage modes resolve the same authority (`ReactorRegistry`'s latest
		// snapshot or the default registry vector) without locking a field.
		let ScanPaths:Vec<std::path::PathBuf> =
			self.ApplicationState.Extension.Registry.GetExtensionScanPaths();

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

		// Update ApplicationState with scanned extensions. Build the complete
		// replacement map first, then install it in one `SetAll` swap (reactor
		// mode publishes one immutable snapshot).
		let mut Scanned:HashMap<String, ExtensionDescriptionStateDTO> =
			HashMap::new();

		for Extension in extensions {
			// The scanner returns camelCase JSON (serde rename_all =
			// "camelCase"). Deserialize directly into
			// ExtensionDescriptionStateDTO.
			match serde_json::from_value::<ExtensionDescriptionStateDTO>(
				Extension.clone(),
			) {
				Ok(DTO) => {
					// Use identifier.value or fall back to name
					let Key = M!(DTO.Identifier
						|> Key("value")
						|> Texted
						|> Or(DTO.Name.as_str()))
					.to_string();

					if !Key.is_empty() {
						let _ = Scanned.insert(Key, DTO);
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

		let ExtensionCount = Scanned.len();

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.ApplicationState.Extension.ScannedExtensions.SetAll(Scanned);

		#[cfg(feature = "ReactorExtensionState")]
		self.ApplicationState.Extension.ScannedExtensions.SetAll(Scanned).await;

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
		match ResolveScannedExtension(
			&self.ApplicationState.Extension.ScannedExtensions,

			&id,
		) {
			Some((_, extension_dto)) => {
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

		let Disabled =
			crate::ExtensionManagement::Enablement::Query::Disabled::Fn(self);

		let PersistedMetadata =
			crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn();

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

			if IncludeDisabled
				|| (MetadataEnabled
					&& !Disabled.iter().any(|ID| ID.eq_ignore_ascii_case(&Key)))

			{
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
		let (ResolvedID, Extension) = match ResolveScannedExtension(
			&self.ApplicationState.Extension.ScannedExtensions,

			&ExtensionID,
		) {
			Some(Found) => Found,

			None => return Ok(None),
		};

		let mut Manifest =
			serde_json::to_value(&Extension).unwrap_or(Value::Null);

		if let Some(Location) =
			crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath::Fn(
				&Extension.ExtensionLocation,
			)

		{

			if let Ok(Content) =
				tokio::fs::read_to_string(&Location.join("package.json")).await
			{
				if let Ok(Parsed) = serde_json::from_str::<Value>(&Content) {
					Manifest = Parsed;

					if let Some(Object) = Manifest.as_object_mut() {
						Object.insert(
							"extensionLocation".to_string(),

							Value::String(
								crate::VSCode::base::common::uri::URI::file::URL::Fn(
									&Location,
								),
							),
						);
					}
				}
			}
		}

		if let Some(Metadata) =
			crate::ExtensionManagement::Enablement::Metadata::Record::Get::Fn(
				&ResolvedID,
			) {
			if let (Some(Target), Some(Source)) =
				(Manifest.as_object_mut(), Metadata.as_object())

			{
				for (Field, Entry) in Source {
					Target.insert(Field.clone(), Entry.clone());
				}
			}
		}

		if let Some(Metadata) = ExtensionMetadata::Get(&ResolvedID) {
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
		let ExtensionID = match ResolveScannedExtension(
			&self.ApplicationState.Extension.ScannedExtensions,

			&ExtensionID,
		) {
			Some((ResolvedID, _)) => ResolvedID,

			None => {
				return Err(Error_Common::Enum::FeatureNotAvailable {
					FeatureName:format!(
						"ExtensionManagement::ActivateExtension('{}')",

						ExtensionID
					),
				});
			},
		};

		let Registry =
			&self.ApplicationState.Feature.MainThread.Services.Extensions;

		if !Registry.Contains(&ExtensionID) {
			crate::MainThreadWrite!(
				Registry,

				Insert(
					ExtensionID.clone(),

					serde_json::json!({
						"extensionId": ExtensionID.clone(),
						"state": "registered",
					}),
				)
			);
		}

		let Reason = serde_json::json!({
			"activationEvent": "*",
			"extensionId": { "value": ExtensionID.clone() },
			"startup": false,
		});

		// Registered -> Activating. Clear any previous failure before the
		// extension-host attempt so a stale error cannot be mistaken for this
		// attempt's outcome. The reactor command closure owns its captures, so
		// clone the identifier and reason the following request still needs.
		let ExtensionIDForUpdate = ExtensionID.clone();

		let ReasonForUpdate = Reason.clone();

		crate::MainThreadWrite!(
			Registry,

			UpdateEntry(&ExtensionID, move |Extension| {
				Extension
					.insert("active".to_string(), serde_json::json!(false));

				Extension.insert(
					"extensionId".to_string(),

					serde_json::json!(ExtensionIDForUpdate.clone()),
				);

				Extension.insert(
					"state".to_string(),

					serde_json::json!("activating"),
				);

				Extension.insert(
					"activateRequestedAt".to_string(),

					serde_json::json!(ActivationNowMillis()),
				);

				Extension.insert("reason".to_string(), ReasonForUpdate.clone());

				Extension.remove("error");

				Extension.remove("failedAt");

				Extension.remove("missingExtensionDependency");
			})
		);

		// `$activate(extensionId, reason)` is the exact-id request on
		// `ExtHostExtensionServiceShape`; it activates this extension (and its
		// dependencies) without fanning out to every extension that shares an
		// activation event. The reply is `true` when the id is in the ext
		// host's `myRegistry` and activation was attempted, `false` when the
		// ext host ignored an unknown id.
		let Outcome = crate::Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",

			"$activate".to_string(),

			serde_json::json!({
				"extensionId": ExtensionID.clone(),
				"reason": Reason,
			}),

			30_000,
		)
		.await;

		if let Some(Error) = {
			let Eliminated:Option<Value> = match Outcome {
				Ok(Value::Bool(true)) => {
					// An activation failure notification may have been
					// processed before this reply; keep that recorded failure
					// instead of overwriting it with Activated.
					let RecordedFailure =
						Registry.Get(&ExtensionID).and_then(|Entry| {
							match Entry.get("state").and_then(Value::as_str) {
								Some("failed") => {
									Some(
										Entry
											.get("error")
											.cloned()
											.unwrap_or_else(|| {
												serde_json::json!(format!(
													"Extension '{}' failed to activate",

													ExtensionID
												))
											}),
									)
								},

								_ => None,
							}
						});

					if let Some(Error) = RecordedFailure {
						Some(Error)
					} else {
						crate::MainThreadWrite!(
							Registry,

							UpdateEntry(&ExtensionID, |Extension| {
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
							})
						);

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

			Eliminated
		} {
			let ErrorForUpdate = Error.clone();

			crate::MainThreadWrite!(
				Registry,

				UpdateEntry(&ExtensionID, move |Extension| {
					Extension
						.insert("active".to_string(), serde_json::json!(false));

					Extension.insert(
						"state".to_string(),

						serde_json::json!("failed"),
					);

					Extension
						.insert("error".to_string(), ErrorForUpdate.clone());

					Extension.insert(
						"failedAt".to_string(),

						serde_json::json!(ActivationNowMillis()),
					);
				})
			);

			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"ExtensionManagement::ActivateExtension('{}'): {}",

					ExtensionID,

					Error.as_str().unwrap_or("activation failed").to_string()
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
		let ExtensionID = match ResolveScannedExtension(
			&self.ApplicationState.Extension.ScannedExtensions,

			&ExtensionID,
		) {
			Some((ResolvedID, _)) => ResolvedID,

			None => {
				return Err(Error_Common::Enum::FeatureNotAvailable {
					FeatureName:format!(
						"ExtensionManagement::DeactivateExtension('{}')",

						ExtensionID
					),
				});
			},
		};

		let Registry =
			&self.ApplicationState.Feature.MainThread.Services.Extensions;

		if !Registry.Contains(&ExtensionID) {
			crate::MainThreadWrite!(
				Registry,

				Insert(
					ExtensionID.clone(),

					serde_json::json!({
						"extensionId": ExtensionID.clone(),
						"state": "registered",
					}),
				)
			);
		}

		// `ExtHostExtensionServiceShape` exposes no `$deactivate` RPC: the ext
		// host's `_deactivate(extensionId)` is internal and only
		// `_deactivateAll` runs on termination. The reserved
		// SubscriptionProvider registry has no extension-owner map either, so
		// this records the Mountain-side transition only; Cocoon disposes its
		// listeners and the host-level ClearAll hooks drop the bookkeeping on
		// the next spawn or kill.
		crate::MainThreadWrite!(
			Registry,

			UpdateEntry(&ExtensionID, |Extension| {
				Extension
					.insert("active".to_string(), serde_json::json!(false));

				Extension.insert(
					"state".to_string(),

					serde_json::json!("deactivated"),
				);

				Extension.insert(
					"deactivatedAt".to_string(),

					serde_json::json!(ActivationNowMillis()),
				);
			})
		);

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
			.state::<Arc<crate::RunTime::ApplicationRunTime::Struct>>()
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

		if crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Fn::Fn(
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
			})?.is_null() {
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
			.state::<Arc<crate::RunTime::ApplicationRunTime::Struct>>()
			.inner()
			.clone();

		if crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionUninstall::Fn(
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
			})?.is_null() {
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
		let ExtensionID = match ResolveScannedExtension(
			&self.ApplicationState.Extension.ScannedExtensions,

			&ExtensionID,
		) {
			Some((ResolvedID, _)) => ResolvedID,

			None => {
				return Err(Error_Common::Enum::FeatureNotAvailable {
					FeatureName:format!(
						"ExtensionManagement::SetExtensionEnabled('{}')",

						ExtensionID
					),
				});
			},
		};

		let Lower = ExtensionID.to_lowercase();

		let mut Disabled =
			match self.ApplicationState.Configuration.GetGlobalMementoValue(
				crate::Constants::DisabledExtensionsStoragePath,
			) {
				Some(Stored) => {
					crate::ExtensionManagement::Enablement::Query::Parse::Fn(
						&Stored,
					)
				},

				None => Vec::new(),
			};

		if Enabled {
			Disabled.retain(|ID| ID != &Lower);
		} else if !Disabled.iter().any(|ID| ID == &Lower) {
			Disabled.push(Lower);
		}

		crate::ExtensionManagement::Enablement::Persist::SetDisabledScoped::Fn(
			self, &Disabled, false,
		)
		.await;

		crate::ExtensionManagement::Enablement::Delta::Sync::Fn(self);

		let mut Metadata = serde_json::Map::new();

		Metadata.insert("enabled".to_string(), Value::Bool(Enabled));

		#[cfg(not(feature = "ReactorExtensionMetadata"))]
		let _ = ExtensionMetadata::Merge(&ExtensionID, &Metadata);

		#[cfg(feature = "ReactorExtensionMetadata")]
		let _ = ExtensionMetadata::Merge(&ExtensionID, &Metadata).await;

		Ok(())
	}
}

/// Resolves `ID` to the scanned extension entry, preferring an exact map key
/// and falling back to an ASCII-case-insensitive match. VS Code treats
/// extension identifiers as case-insensitive, while the scanner keys entries
/// by the manifest's identifier casing.
fn ResolveScannedExtension(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct,

	ID:&str,
) -> Option<(String, ExtensionDescriptionStateDTO)> {

	match Scanned
		.ScannedExtensions
		.read(ID, |Key, Extension| (Key.clone(), Extension.clone()))

	{
		Some(Found) => Some(Found),

		None => {
			Scanned
				.ScannedExtensions
				.range_cloned::<String, _>(..)
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(ID))
		},
	}
}

use std::{collections::HashMap, sync::Arc};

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
	URIHandler,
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
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::{
			ApplicationState::Struct as ApplicationState,
			FeatureState::ExtensionMetadata,
		},
	},
	dev_log,
};

// Import the macro for generating trait implementations
// Note: Macros annotated with #[macro_export] are available at crate root
use crate::impl_provider;

use super::super::{
	Helpers::ActivationNowMillis::Fn as ActivationNowMillis,
	Types::MountainEnvironment::Struct as MountainEnvironment,
};

#[cfg(all(test, not(feature = "ReactorExtensionState")))]
mod Test {
	use super::ResolveScannedExtension;

	use crate::ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::Struct as ScannedExtensions,
	};

	fn Extension(Identifier:&str) -> ExtensionDescriptionStateDTO {
		serde_json::from_value(serde_json::json!({
			"identifier": { "value": Identifier },
			"name": "Test",
			"publisher": "acme",
			"version": "1.0.0",
		}))
		.expect("extension DTO")
	}

	#[test]
	fn resolve_scanned_extension_matches_identifier_case_insensitively() {
		let State = ScannedExtensions::default();

		State.AddOrUpdate(
			"Acme.MixedCase".to_string(),

			Extension("Acme.MixedCase"),
		);

		assert_eq!(
			ResolveScannedExtension(&State, "acme.mixedcase")
				.map(|(Key, _)| Key),

			Some("Acme.MixedCase".to_string())
		);

		assert_eq!(
			ResolveScannedExtension(&State, "Acme.MixedCase")
				.map(|(Key, _)| Key),

			Some("Acme.MixedCase".to_string())
		);

		assert!(ResolveScannedExtension(&State, "acme.missing").is_none());
	}
}
