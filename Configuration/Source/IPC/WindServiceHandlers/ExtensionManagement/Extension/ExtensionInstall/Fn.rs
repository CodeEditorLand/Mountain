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
/// A gallery download additionally verifies a registry-published signature
/// archive inside `Gallery::API::Download_With_Options` (unless the options
/// turn that check off) before this plan runs.
///
/// Opt-in proactor path: with `ReactorExtensionState` compiled and
/// `LAND_EXTENSION_INSTALL_PROACTOR` enabled, a request that names a local
/// `.vsix` or a gallery identifier runs as a single-flight proactor flight
/// (`InstallProactor::Bridge::Execute`): prepare (download + checksum +
/// signature) is cancellable and deadline-bound, commit (blocking install +
/// post-install state update) is non-cancellable. With the feature off or the
/// gate unset, `Run` keeps the original direct pipeline.
///
/// # Errors
///
/// Returns an error string when the gallery download fails, checksum or
/// signature verification fails, the blocking install task fails to join or
/// `VSIXInstaller::InstallVSIX` fails. Signature failures keep their
/// `InstallError` detail and add an actionable hint through
/// `Signature_Error_Message::Fn`.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Runtime: Arc<ApplicationRunTime>,

	Args: Vec<Value>,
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

	#[cfg(feature = "ReactorExtensionState")]
	let Outcome =
		if crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::Runtime::Enabled()

		{
			match Proactor_Work(
				ApplicationHandle.clone(),

				Runtime.clone(),

				Args.clone(),
			) {
				Some(Work) => {
					crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Bridge::Execute(
						Work,
					)
					.await
				},

				None => Run(ApplicationHandle, Runtime, Args).await,
			}
		} else {
			Run(ApplicationHandle, Runtime, Args).await
		};

	#[cfg(not(feature = "ReactorExtensionState"))]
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

/// The verified VSIX path and install platform resolved by the prepare stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InstallPlan {
	/// Verified local VSIX path (downloaded gallery cache file or caller
	/// path).
	pub(crate) VsixPath: std::path::PathBuf,

	/// Optional requested target platform; `None` lets
	/// `InstallVSIX_WithPlatform` derive it from the VSIX file name.
	pub(crate) RequestedPlatform: Option<String>,
}

/// Builds the opt-in proactor flight for one install request, or `None` when
/// the arguments name neither a local `.vsix` nor a gallery identifier (the
/// legacy `Run` then keeps its null no-op answer).
#[cfg(feature = "ReactorExtensionState")]
pub(crate) fn Proactor_Work(
	ApplicationHandle:AppHandle,

	Runtime:Arc<ApplicationRunTime>,

	Args:Vec<Value>,
) -> Option<crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Work>
{
	use crate::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::{
		Key::{FlightKey, Kind, Options_Fingerprint},
		Outcome::{Failure, Stage},
		Work::{Box_Future, Commit_Handler, Prepare_Handler, Reply, Work},
	};

	let LocalVSIX = VSIXPathFromArgs(&Args).filter(|Path| {
		Path.extension()
			.and_then(|Value| Value.to_str())
			.is_some_and(|Extension| Extension.eq_ignore_ascii_case("vsix"))
	});

	let Key = match LocalVSIX {
		Some(Path) => FlightKey::Local(Path.to_string_lossy().as_ref()),

		None => {
			let (Identifier, Version, TargetPlatform) = Gallery_Target(&Args)?;

			let Options = crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(
				&Args,
			);

			FlightKey::Gallery(
				Kind::Install,
				&Identifier,
				&Version,
				&TargetPlatform,
				&Options_Fingerprint(&Options),
			)
		},
	};

	let Prepare_Args = Args.clone();

	let Prepare: Prepare_Handler =
		Arc::new(move |_attempt: u32| -> Box_Future<Result<Reply, Failure>> {
			let Args = Prepare_Args.clone();

			Box::pin(async move {
				match Prepare_Install(&Args).await {
					Ok(Some(Plan)) => Ok(Reply::Prepared(Plan)),

					Ok(None) => {
						Err(Failure {
							stage: Stage::Preparing,

							message: String::from(
								"extensions:install: no VSIX path or \
								 gallery identifier in arguments",
							),
						})
					},

					Err(Message) => {
						Err(Failure {
							stage: Stage::Preparing,
							message: Message,
						})
					},
				}
			})
		});

	let Commit_Handle = ApplicationHandle;

	let Commit_Runtime = Runtime;

	let Commit_Args = Args;

	Some(Work::Install(Key, Prepare, {
		let Eliminated: Commit_Handler = Arc::new(
			move |Plan: InstallPlan| -> Box_Future<Result<Reply, Failure>> {
				let ApplicationHandle = Commit_Handle.clone();

				let Runtime = Commit_Runtime.clone();

				let Args = Commit_Args.clone();

				Box::pin(async move {
					match Commit_Install(
						ApplicationHandle,
						Runtime,
						Args,
						Plan,
						crate::IPC::DevLog::NowNano::Fn(),
					)
					.await
					{
						Ok(Envelope) => Ok(Reply::Value(Envelope)),

						Err(Message) => {
							Err(Failure {
								stage: Stage::Committing,
								message: Message,
							})
						},
					}
				})
			},
		);

		Eliminated
	}))
}

/// Installs a local VSIX or a gallery identifier's VSIX; `Fn` logs every
/// failure with the extension identifier before returning it to the caller.
async fn Run(
	ApplicationHandle: AppHandle,

	Runtime: Arc<ApplicationRunTime>,

	Args: Vec<Value>,
) -> Result<Value, String> {
	let OTelStart = crate::IPC::DevLog::NowNano::Fn();

	let Some(Plan) = Prepare_Install(&Args).await? else {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Extension:ExtensionInstall",
			),
		);
	};

	Commit_Install(ApplicationHandle, Runtime, Args, Plan, OTelStart).await
}

/// Prepare stage: resolve the local or gallery VSIX, download it when needed
/// and verify the supplied checksum and requested signature. Writes only the
/// gallery cache (atomically, through `Download_With_Options`); never touches
/// an extension install directory.
///
/// Returns `Ok(None)` for the legacy missing-argument / non-`.vsix` no-op
/// answer, `Ok(Some(Plan))` for a verified VSIX and `Err(String)` for every
/// download, checksum or signature failure.
pub(crate) async fn Prepare_Install(
	Args: &[Value],
) -> Result<Option<InstallPlan>, String> {
	let OTelStart = crate::IPC::DevLog::NowNano::Fn();

	let Options =
		crate::ExtensionManagement::Gallery::Options::Query_Options::OptionsQuery_Options::From_Args(Args);

	let ExpectedChecksum = Expected_Checksum(Args);

	let LocalVSIX = VSIXPathFromArgs(Args).filter(|Path| {
		Path.extension()
			.and_then(|Value| Value.to_str())
			.is_some_and(|Extension| Extension.eq_ignore_ascii_case("vsix"))
	});

	let (VSIXPath, RequestedPlatform): (std::path::PathBuf, Option<String>) =
		match LocalVSIX {
			Some(Path) => (Path, None),

			None => {
				let (Identifier, Version, TargetPlatform) = match Gallery_Target(
					Args,
				) {
					Some(Target) => Target,

					None => {
						match VSIXPathFromArgs(Args) {
							None => {
								dev_log!(
									"extensions",
									"extensions:install no-op: Arguments[0] missing or \
								 non-file URI"
								);

								otel_span!(
										Common::Generated::TelemetrySchema::Event::ExtensionsInstallNoopMissingArgument.ID(),

										OTelStart
									);
							},

							Some(Path) => {
								dev_log!(
									"extensions",
									"extensions:install no-op: {} is not a .vsix",
									Path.display()
								);

								otel_span!(
										Common::Generated::TelemetrySchema::Event::ExtensionsInstallNoopNotVSIX.ID(),

										OTelStart
									);
							},
						}

						return Ok(None);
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

	match Signature_Plan(Args) {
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

			// Every check beyond integrity is a typed gap recorded on the
			// report; the log names them so the reader never mistakes the
			// integrity-only result for anchored trust.
			dev_log!(
				"extensions",
				"extensions:install signature integrity verified \
				 (untrusted signer): signer='{}' issuer='{}' \
				 certificateValid={} entries={} notEvaluated='{}' \
				 archive={}",
				Report.SignerSubject,
				Report.SignerIssuer,
				Report.SignerCertificateValid,
				Report.VerifiedEntries,
				Report.Evaluation.Gaps().join(", "),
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

			// `Require_Trusted` accepted the signer only because its
			// certificate is valid and its SHA-256 matched a configured pin
			// (`LAND_EXTENSION_TRUST_ANCHOR_SHA256` or the product document's
			// `extensionsGallery.trustedSignerSHA256`); the pin anchors the
			// leaf certificate only, so the report's evaluation still names
			// every check it could not evaluate.
			dev_log!(
				"extensions",
				"extensions:install trusted signature verified (leaf pin \
				 only): signer='{}' issuer='{}' certificateSHA256={} \
				 entries={} notEvaluated='{}' archive={}",
				Report.SignerSubject,
				Report.SignerIssuer,
				Report.CertificateSHA256,
				Report.VerifiedEntries,
				Report.Evaluation.Gaps().join(", "),
				SignatureArchivePath.display()
			);
		},
	}

	Ok(Some(InstallPlan { VsixPath: VSIXPath, RequestedPlatform }))
}

/// Commit stage: run the blocking `VSIXInstaller` staging/swap and every
/// post-install state update (metadata overlay, previous-version cleanup,
/// scanned-extension registry, scan-generation bump, Cocoon delta, installed
/// event and `ILocalExtension` envelope). Called only for a flight that is
/// still current and not cancelled; it is never run under a deadline.
pub(crate) async fn Commit_Install(
	ApplicationHandle: AppHandle,

	Runtime: Arc<ApplicationRunTime>,

	Args: Vec<Value>,

	Plan: InstallPlan,

	OTelStart: u64,
) -> Result<Value, String> {
	let VSIXPath = Plan.VsixPath;

	let RequestedPlatform = Plan.RequestedPlatform;

	let InstallRoot = UserExtensionDirectory();

	let Joined = M!(Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
		VSIXInstaller::Install::InstallVSIX_WithPlatform::Fn(
			&VSIXPath,

			&InstallRoot,

			RequestedPlatform.as_deref(),
		)
	}).await
	.await
	|> Context("extensions:install join error"))?;

	let mut Outcome = Joined.map_err(|Error| Install_Error_Message(&Error))?;

	// Install options the workbench sent as `Args[1]`: the profile location
	// the completed-install event must echo, the operation (Install/Update/
	// Migrate), and the pinned/scoped/pre-release metadata upstream's
	// `InstallExtensionInProfileTask` persists.
	let Options = Args.get(1).filter(|Each| Each.is_object());

	let IsGallery = Gallery_Target(&Args).is_some();

	let Operation = Install_Options::Operation(Options);

	let ProfileLocation = Install_Options::ProfileLocation(Options);

	// The scanner's previous description of this identifier (if any) feeds
	// both the metadata defaults (keep an existing pin/pre-release/scope) and
	// the update cleanup below.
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

	// Start from the scanner's previous description overlaid with persisted
	// metadata, so an existing pin/pre-release/scope survives an install that
	// sends no explicit option for it (the scanner's raw description does not
	// carry the persisted flags).
	let mut Existing =
		Previous.as_ref().map(|(_, Description)| Description.clone());

	if let Some(Description) = Existing.as_mut() {
		crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With::Fn(
			Description,

			&crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn(),
		);
	}

	let Fields = Install_Options::Metadata(
		Options,
		Args.first(),
		Existing.as_ref(),
		IsGallery,
	);

	let ProfileLocationKey = ProfileLocation.as_ref().map(|Each| {
		match Each {
			Value::String(Text) => Text.clone(),

			Other => Other.to_string(),
		}
	});

	Install_Options::Persist(
		&Outcome.Identifier,
		&Fields,
		ProfileLocationKey.as_deref(),
	)
	.await;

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

				// swallow-policy: justified: cleanup of the replaced extension path is best-effort; join result is informational
				let _ = Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
					VSIXInstaller::Install::UninstallExtension::Fn(
						&Previous_Path_For_Blocking,
					)
				}).await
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
		Common::Generated::TelemetrySchema::Event::ExtensionsInstallOK.ID(),

		OTelStart,

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::ExtensionIdentifier,

				Outcome.Identifier.as_str()
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::ExtensionVersion,

				Outcome.Version.as_str()
			),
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
		|| Hosted::ExtensionCompatibility::Version::Is_PreRelease::Fn(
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
		"updated": Operation == 3,
		"validations": Validations,
	});

	if let Some(Timestamp) = Description.InstalledTimestamp {
		if let Value::Object(ref mut Fields) = Envelope {
			Fields.insert("installedTimestamp".to_string(), json!(Timestamp));
		}
	}

	// Emit the completed install with the full `ILocalExtension` envelope as
	// `local`, the `profileLocation` the renderer sent in install options, and
	// the `operation` those options named (`2` Install, `3` Update, `4`
	// Migrate). VS Code's
	// `ExtensionsWorkbenchService.onDidInstallExtensions` adds the extension
	// to its `installed` list only from `event.local`, and
	// `ProfileAwareExtensionManagementChannelClient.filterEvent` drops events
	// whose `profileLocation` does not equal the current profile's
	// `extensionsResource`. An event carrying only `identifier`/`location`/
	// `version` therefore left the Extensions view empty and
	// `waitAndGetInstalledExtension` waiting after a successful install.
	let mut EventPayload = json!({
		"identifier": Outcome.Identifier,
		"local": Envelope.clone(),
		"location": crate::VSCode::base::common::uri::URI::file::URL::Fn(
			&Outcome.InstalledAt,
		),
		"operation": Operation,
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
	Install_Options,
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
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::base::common::uri::URI::file::Fn as URIFromFilePath,
	dev_log,
};
