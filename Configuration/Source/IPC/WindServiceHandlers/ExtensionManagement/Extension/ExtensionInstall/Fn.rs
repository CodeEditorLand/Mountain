//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Fn::Fn: `extensions:install` handler

/// Installs a local VSIX, or a gallery identifier's VSIX after downloading it,
/// and answers its `ILocalExtension` envelope.
///
/// Signature handling is selected by `Signature_Plan::Fn(&Args)`: neither a
/// signature flag nor a detached signature archive keeps the existing install
/// behaviour; a supplied `signatureArchivePath`/`signatureArchive` verifies
/// integrity with `Verify_Signature_Archive::Fn` (or the strict
/// `Require_Trusted::Fn` when `requireTrusted` is true); verification requested
/// without a usable archive runs the single-path `Verify_Signature::Fn`, which
/// refuses with `SignatureArchiveRequired`.
///
/// # Errors
///
/// Returns an error string when the gallery download fails, checksum or
/// signature verification fails, the blocking install task fails to join or
/// `VSIXInstaller::InstallVSIX` fails. Signature failures keep their
/// `InstallError` detail and add an actionable hint through
/// `Signature_Error_Message::Fn`.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Runtime:Arc<ApplicationRunTime>,

	Args:Vec<Value>,
) -> Result<Value, String> {
	let Subject = Args
		.first()
		.map(|Each| {
			Each.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Each.get("id").and_then(Value::as_str).map(str::to_string)
				})
				.or_else(|| Each.as_str().map(str::to_string))
				.unwrap_or_default()
		})
		.unwrap_or_default();

	let Outcome = Run(ApplicationHandle, Runtime, Args).await;

	if let Err(Error) = &Outcome {
		dev_log!(
			"extensions",
			"extensions:install failed for '{}': {}",
			Subject,
			Error
		);
	}

	Outcome
}

/// Installs a local VSIX or a gallery identifier's VSIX; `Fn` logs every
/// failure with the extension identifier before returning it to the caller.
async fn Run(
	ApplicationHandle:AppHandle,

	Runtime:Arc<ApplicationRunTime>,

	Args:Vec<Value>,
) -> Result<Value, String> {
	let OTELStart = crate::IPC::DevLog::NowNano::Fn();

	let Options =
		crate::ExtensionManagement::Gallery::Options::Query_Options::Struct::From_Args(&Args);

	let ExpectedChecksum = Expected_Checksum(&Args);

	let LocalVSIX = VSIXPathFromArgs(&Args).filter(|Path| {
		Path.extension()
			.and_then(|Value| Value.to_str())
			.is_some_and(|Extension| Extension.eq_ignore_ascii_case("vsix"))
	});

	let (VSIXPath, RequestedPlatform):(std::path::PathBuf, Option<&str>) =
		match LocalVSIX {
			Some(Path) => (Path, None),

			None => {
				let (Identifier, Version, TargetPlatform) =
					match Gallery_Target(&Args) {
						Some(Target) => Target,

						None => {
							match VSIXPathFromArgs(&Args) {
								None => {
									dev_log!(
										"extensions",
										"extensions:install no-op: Arguments[0] missing or \
								 non-file URI"
									);

									otel_span!(
										"extensions:install:noop-missing-arg",
										OTELStart
									);
								},

								Some(Path) => {
									dev_log!(
										"extensions",
										"extensions:install no-op: {} is not a .vsix",
										Path.display()
									);

									otel_span!(
										"extensions:install:noop-not-vsix",
										OTELStart
									);
								},
							}

							return Store::Foundation::Discard::Ack::Fn(
								Store::Foundation::Discard::Reason::Struct::New(
									"Extension:ExtensionInstall",
								),
							);
						},
					};

				dev_log!(
					"extensions",
					"extensions:install gallery: {} @ {} (targetPlatform={})",
					Identifier,
					match Version.is_empty() {
						true => "latest",

						false => Version.as_str(),
					},
					match TargetPlatform.is_empty() {
						true => "host",

						false => TargetPlatform.as_str(),
					},
				);

				let URI =
				crate::ExtensionManagement::Gallery::API::Download::Download_With_Options::Fn(
					&Identifier,

					&Version,

					&TargetPlatform,

					&Options,
				)
				.await?;

				// `Download_With_Options` names the cached file after the
				// platform it actually selected (`...@win32-x64.vsix`, or no
				// suffix for a universal asset). Let `InstallVSIX_WithPlatform`
				// derive the install platform from that file name instead of
				// stamping the requested platform: a universal fallback for a
				// host-platform request must stay a universal install.
				(
					VSIXPathFromArgs(&[URI]).ok_or_else(|| {
						String::from(
							"extensions:install: gallery download returned no VSIX path",
						)
					})?,
					None,
				)
			},
		};

	if let Some(Expected) = &ExpectedChecksum {
		VSIXInstaller::Verify::Verify_SHA256::Fn(&VSIXPath, Expected).map_err(
			|Error| {
				format!(
					"extensions:install checksum verification failed: {Error}"
				)
			},
		)?;
	}

	match Signature_Plan(&Args) {
		SignatureVerificationPlan::Skip => {},

		SignatureVerificationPlan::SinglePath => {
			VSIXInstaller::Verify::Verify_Signature::Fn(&VSIXPath)
				.map_err(|Error| Signature_Error_Message(&Error))?;
		},

		SignatureVerificationPlan::Archive(SignatureArchivePath) => {
			let Report = VSIXInstaller::Verify::Verify_Signature_Archive::Fn(
				&VSIXPath,
				&SignatureArchivePath,
			)
			.map_err(|Error| Signature_Error_Message(&Error))?;

			dev_log!(
				"extensions",
				"extensions:install signature integrity verified \
				 (untrusted signer): signer='{}' issuer='{}' \
				 certificateValid={} entries={} archive={}",
				Report.SignerSubject,
				Report.SignerIssuer,
				Report.SignerCertificateValid,
				Report.VerifiedEntries,
				SignatureArchivePath.display()
			);
		},

		SignatureVerificationPlan::RequireTrusted(SignatureArchivePath) => {
			let Report =
				VSIXInstaller::Verify::Verify_Signature_Archive::Require_Trusted::Fn(
					&VSIXPath,

					&SignatureArchivePath,
				)
				.map_err(|Error| Signature_Error_Message(&Error))?;

			// This build carries no trust anchors, so `Require_Trusted` is
			// expected to refuse; keep the report log for a future trust
			// store.
			dev_log!(
				"extensions",
				"extensions:install trusted signature verified: \
				 signer='{}' issuer='{}' entries={} archive={}",
				Report.SignerSubject,
				Report.SignerIssuer,
				Report.VerifiedEntries,
				SignatureArchivePath.display()
			);
		},
	}

	let InstallRoot = UserExtensionDirectory();

	let Joined = M!(tokio::task::spawn_blocking(move || {
		VSIXInstaller::Install::InstallVSIX_WithPlatform::Fn(
			&VSIXPath,

			&InstallRoot,

			RequestedPlatform.as_deref(),
		)
	})
	.await
	|> Context("extensions:install join error"))?;

	let mut Outcome = Joined.map_err(|Error| Install_Error_Message(&Error))?;

	// Overlay persisted metadata (pinned, preRelease, scopes, ...) so the
	// returned envelope agrees with the next `extensions:getInstalled` read.
	crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply::Fn(
		&mut Outcome.Description,
	);

	// Update path: when the scanner already knows a different version of this
	// identifier under the user extension root, remove that old directory
	// after the new version is in place so an uninstall of the new version
	// cannot make the stale version reappear. A built-in or out-of-root
	// location is never removed.
	let UserRoot = UserExtensionDirectory();

	let Previous = match Runtime
		.Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.Get(&Outcome.Identifier)
	{
		Some(Previous) => Some((Outcome.Identifier.clone(), Previous)),

		None => {
			Runtime
				.Environment
				.ApplicationState
				.Extension
				.ScannedExtensions
				.GetAll()
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(&Outcome.Identifier))
				.map(|(Key, Previous)| (Key, Previous))
		},
	};

	if let Some((Previous_Key, Previous)) = Previous {
		if let Some(Previous_Path) =
			crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath::Fn(
				&Previous.ExtensionLocation,
			)

		{
			let Previous_Canonical = Previous_Path.canonicalize().ok();

			let Installed_Canonical = Outcome.InstalledAt.canonicalize().ok();

			let Same = match (&Previous_Canonical, &Installed_Canonical) {
				(Some(Previous), Some(Installed)) => Previous == Installed,

				_ => Previous_Path == Outcome.InstalledAt,
			};

			let Root_Canonical =
				UserRoot.canonicalize().unwrap_or_else(|_| UserRoot.clone());

			let Inside = Previous_Path.starts_with(Root_Canonical.as_path())

				|| Previous_Canonical
					.as_ref()
					.is_some_and(|Each| {
						Each.starts_with(Root_Canonical.as_path())
					});

			if !Same && Inside {
				let Previous_Path_For_Blocking = Previous_Path.clone();

				let _ = tokio::task::spawn_blocking(move || {
					VSIXInstaller::Install::UninstallExtension::Fn(
						&Previous_Path_For_Blocking,
					)
				})
				.await;
			}
		}

		// A case-different scanner key would otherwise leave two entries for
		// one identifier in the registry.
		if Previous_Key != Outcome.Identifier {
			#[cfg(not(feature = "ReactorExtensionState"))]
			Runtime
				.Environment
				.ApplicationState
				.Extension
				.ScannedExtensions
				.Remove(&Previous_Key);

			#[cfg(feature = "ReactorExtensionState")]
			Runtime
				.Environment
				.ApplicationState
				.Extension
				.ScannedExtensions
				.Remove(&Previous_Key)
				.await;
		}
	}

	#[cfg(not(feature = "ReactorExtensionState"))]
	Runtime
		.Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.AddOrUpdate(Outcome.Identifier.clone(), Outcome.Description.clone());

	#[cfg(feature = "ReactorExtensionState")]
	Runtime
		.Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.AddOrUpdate(Outcome.Identifier.clone(), Outcome.Description.clone())
		.await;

	// Invalidate the cached `extensions:getInstalled` responses so the next
	// read reflects the freshly installed extension.
	crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn();

	let Descriptor =
		serde_json::to_value(&Outcome.Description).unwrap_or(Value::Null);

	NotifyCocoonDeltaExtensions(
		vec![Descriptor.clone()],
		Vec::new(),
		Runtime.Environment.KnownLanguageIDs(),
	);

	dev_log!(
		"extensions",
		"extensions:install succeeded: {} v{} at {}",
		Outcome.Identifier,
		Outcome.Version,
		Outcome.InstalledAt.display()
	);

	otel_span!(
		"extensions:install:ok",
		OTELStart,
		&[
			("extension.identifier", Outcome.Identifier.as_str()),
			("extension.version", Outcome.Version.as_str()),
		]
	);

	// ILocalExtension envelope - matches `ExtensionsGetInstalled`
	// so VS Code's ExtensionEnablementService merges it into the sidebar.
	// `location` must carry `$mid: 1` so the renderer's `URI.revive()`
	// runs; otherwise `resources.joinPath(local.location, ...)` hits
	// `uri.with is not a function`. Routed through `URIFromFilePath` so
	// the marker never drops off.
	let Description = &Outcome.Description;

	let TargetPlatform = Description
		.TargetPlatform
		.clone()
		.unwrap_or_else(|| "undefined".to_string());

	let IsPreReleaseVersion = Description.PreRelease
		|| crate::ExtensionManagement::Gallery::Platform::Version::Is_PreRelease::Fn(
			&Description.Version,
		);

	let Source =
		Description.Source.clone().unwrap_or_else(|| "vsix".to_string());

	let PublisherID = Description
		.PublisherID
		.clone()
		.map(Value::String)
		.unwrap_or(Value::Null);

	let Validations =
		Description.Validations.clone().unwrap_or_else(|| json!([]));

	let mut Identifier = json!({ "id": Outcome.Identifier });

	if let Some(UUID) = &Description.UUID {
		if let Value::Object(ref mut Fields) = Identifier {
			Fields.insert("uuid".to_string(), Value::String(UUID.clone()));
		}
	}

	// `Descriptor` is the extension-host description and keeps its
	// `extensionLocation` string for `NotifyCocoonDeltaExtensions`; the
	// `ILocalExtension.manifest` inside the envelope must not carry it.
	// VS Code's `toExtensionDescription` spreads `...extension.manifest` after
	// `extensionLocation: extension.location`, so a string copy here would
	// replace the revived URI and make `getExtensionManagementServer` throw
	// `Invalid Extension file:///...`.
	let mut Manifest = Descriptor.clone();

	if let Value::Object(ref mut Fields) = Manifest {
		Fields.remove("extensionLocation");
	}

	let mut Envelope = json!({
		"forceAutoUpdate": false,
		"hasPreReleaseVersion": Description.HasPreReleaseVersion,
		"identifier": Identifier,
		"isApplicationScoped": Description.IsApplicationScoped,
		"isBuiltin": false,
		"isMachineScoped": Description.IsMachineScoped,
		"isPreReleaseVersion": IsPreReleaseVersion,
		"isValid": true,
		"isWorkspaceScoped": Description.IsWorkspaceScoped,
		"location": URIFromFilePath(Outcome.InstalledAt.to_string_lossy()),
		"manifest": Manifest,
		"pinned": Description.Pinned,
		"preRelease": Description.PreRelease,
		"private": false,
		"publisherId": PublisherID,
		"size": 0,
		"source": Source,
		"targetPlatform": TargetPlatform,
		"type": 1,
		"updated": false,
		"validations": Validations,
	});

	if let Some(Timestamp) = Description.InstalledTimestamp {
		if let Value::Object(ref mut Fields) = Envelope {
			Fields.insert("installedTimestamp".to_string(), json!(Timestamp));
		}
	}

	// Emit the completed install with the full `ILocalExtension` envelope as
	// `local`, the `profileLocation` the renderer sent in install options, and
	// `operation: 2` (InstallOperation.Install). VS Code's
	// `ExtensionsWorkbenchService.onDidInstallExtensions` adds the extension
	// to its `installed` list only from `event.local`, and
	// `ProfileAwareExtensionManagementChannelClient.filterEvent` drops events
	// whose `profileLocation` does not equal the current profile's
	// `extensionsResource`. An event carrying only `identifier`/`location`/
	// `version` therefore left the Extensions view empty and
	// `waitAndGetInstalledExtension` waiting after a successful install.
	let ProfileLocation = Args
		.get(1)
		.and_then(|Options| Options.get("profileLocation"))
		.filter(|Location| Location.is_object())
		.cloned();

	let mut EventPayload = json!({
		"identifier": Outcome.Identifier,
		"local": Envelope.clone(),
		"location": crate::VSCode::base::common::uri::URI::file::URL::Fn(
			&Outcome.InstalledAt,
		),
		"operation": 2,
		"version": Outcome.Version,
	});

	if let Some(Location) = ProfileLocation {
		EventPayload["profileLocation"] = Location;
	}

	match ApplicationHandle.emit("sky://extensions/installed", EventPayload) {
		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: failed to emit sky://extensions/installed: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	Ok(Envelope)
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use super::{
	Expected_Checksum::Fn as Expected_Checksum,
	Gallery_Target::Fn as Gallery_Target,
	Install_Error_Message::Fn as Install_Error_Message,
	Signature_Error_Message::Fn as Signature_Error_Message,
	Signature_Plan::{Fn as Signature_Plan, Plan as SignatureVerificationPlan},
};
use crate::{
	ExtensionManagement::VSIXInstaller,
	IPC::WindServiceHandlers::ExtensionManagement::Extension::{
		NotifyCocoonDeltaExtensions::Fn::Fn as NotifyCocoonDeltaExtensions,
		UserExtensionDirectory::Fn as UserExtensionDirectory,
		VSIXPathFromArgs::Fn as VSIXPathFromArgs,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	VSCode::base::common::uri::URI::file::Fn as URIFromFilePath,
	dev_log,
};
