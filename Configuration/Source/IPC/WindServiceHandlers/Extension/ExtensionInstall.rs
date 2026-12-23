//! # LibraryMountain::IPC::WindServiceHandlers::Extension::ExtensionInstall: `extensions:install` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Runtime, Args) -> Result<Value, String>`: installs
//!   the local `.vsix` named by `Args[0]` into the user extension directory,
//!   records it in `ScannedExtensions`, bumps the `getInstalled` scan
//!   generation, notifies Cocoon of the delta, emits
//!   `sky://extensions/installed` and answers the `ILocalExtension` envelope.
//! - When `Args[0]` is not a `.vsix` path but a gallery identifier
//!   (`publisher.name` string or `{id, version, targetPlatform}` object), the
//!   VSIX is resolved and downloaded through `ExtensionManagement::Gallery::
//!   Download` into the extension cache and the downloaded path runs through
//!   the same `VSIXInstaller::InstallVSIX` pipeline and post-install steps.
//! - `MUST` return the envelope with a `$mid: 1` location built by
//!   `URIFromFilePath`.
//! - When the scanner already knows a different version of the identifier under
//!   the user extension root, that old directory is removed after the new
//!   version is installed (best effort); a built-in or out-of-root location is
//!   never removed.
//! - Refuses a missing/non-file argument that is not a gallery identifier or a
//!   non-`.vsix` path that is not a gallery identifier with a `null` no-op, and
//!   gallery-download, join/install failures with error strings (mechanism:
//!   `Result`, `match`).
//!
//! ## Limits
//!
//! - Gallery downloads come from the registry through
//!   `Gallery::Download_With_Options`, which verifies a published SHA-256 when
//!   the registry metadata carries one and leaves the cached VSIX under
//!   `<FiddeeRoot>/cache/extensions/`. An install argument object carrying a
//!   `sha256`/`checksum`/`hash` digest is verified against the local VSIX with
//!   `VSIXInstaller::Verify_SHA256` before extraction. Signature verification
//!   is not implemented: an argument object that requests it
//!   (`verifySignature`/`signatureVerification` true, or a non-empty
//!   `signature` field) is refused through `VSIXInstaller::Verify_Signature`
//!   with an explicit unsupported error instead of a silent pass.
//! - The `targetPlatform` field of an identifier object
//!   (`properties.targetPlatform` or a top-level `targetPlatform`) selects the
//!   platform-specific asset through `Gallery::Download_With_Options`; an
//!   absent value selects the host platform. The selected platform is passed to
//!   `VSIXInstaller::InstallVSIX_WithPlatform` so the install directory and
//!   returned description carry it.
//! - Emit failures are logged and do not fail the install.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::{
	ExtensionManagement::VSIXInstaller,
	IPC::{
		URIComponents::FromFilePath::Fn as URIFromFilePath,
		WindServiceHandlers::Extension::{
			NotifyCocoonDeltaExtensions::Fn as NotifyCocoonDeltaExtensions,
			UserExtensionDirectory::Fn as UserExtensionDirectory,
			VSIXPathFromArgs::Fn as VSIXPathFromArgs,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// The gallery identifier, optional version and optional target platform named
/// by `Args[0]`: a `publisher.name` string or an object with `id` (or
/// `identifier.id`), `version` and `properties.targetPlatform` (or a top-level
/// `targetPlatform`). Returns `None` for a local path, a `file:` URI or a
/// `.vsix`.
fn Gallery_Target(Args:&[Value]) -> Option<(String, String, String)> {
	let First = Args.first()?;

	let (Identifier, Version, TargetPlatform) = match First {
		Value::String(Text) => {
			(Text.trim().to_string(), String::new(), String::new())
		},

		Other => {
			let Identifier = Other
				.get("id")
				.and_then(Value::as_str)
				.or_else(|| {
					Other
						.get("identifier")
						.and_then(|Identifier| Identifier.get("id"))
						.and_then(Value::as_str)
				})?
				.trim()
				.to_string();

			let Version = Other
				.get("version")
				.and_then(Value::as_str)
				.unwrap_or("")
				.trim()
				.to_string();

			let TargetPlatform = Other
				.get("properties")
				.and_then(|Properties| Properties.get("targetPlatform"))
				.or_else(|| Other.get("targetPlatform"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.trim()
				.to_string();

			(Identifier, Version, TargetPlatform)
		},
	};

	if Identifier.is_empty()
		|| !Identifier.contains('.')
		|| Identifier.contains('/')
		|| Identifier.contains('\\')
		|| Identifier.ends_with(".vsix")
		|| std::path::Path::new(&Identifier).exists()
	{
		return None;
	}

	Some((Identifier, Version, TargetPlatform))
}

/// A SHA-256 digest supplied by the install argument object, when present.
fn Expected_Checksum(Args:&[Value]) -> Option<String> {
	let First = Args.first()?;

	for Key in ["sha256", "checksum", "hash"] {
		if let Some(Text) = First.get(Key).and_then(Value::as_str) {
			let Text = Text.trim();

			if Text.len() == 64
				&& Text.chars().all(|Character| Character.is_ascii_hexdigit())
			{
				return Some(Text.to_string());
			}
		}
	}

	None
}

/// Whether the install argument object asks for VSIX signature verification.
fn Requests_Signature_Verification(Args:&[Value]) -> bool {
	let Some(First) = Args.first() else {
		return false;
	};

	for Key in ["verifySignature", "signatureVerification"] {
		if First.get(Key).and_then(Value::as_bool) == Some(true) {
			return true;
		}
	}

	match First.get("signature") {
		Some(Value::String(Text)) => !Text.trim().is_empty(),

		Some(Value::Object(Fields)) => !Fields.is_empty(),

		_ => false,
	}
}

/// Installs a local VSIX, or a gallery identifier's VSIX after downloading it,
/// and answers its `ILocalExtension` envelope.
///
/// # Errors
///
/// Returns an error string when the gallery download fails, the blocking
/// install task fails to join or `VSIXInstaller::InstallVSIX` fails.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Runtime:Arc<ApplicationRunTime>,

	Args:Vec<Value>,
) -> Result<Value, String> {
	let OTELStart = crate::IPC::DevLog::NowNano::Fn();

	let Options =
		crate::ExtensionManagement::Gallery::Query_Options::From_Args(&Args);

	let ExpectedChecksum = Expected_Checksum(&Args);

	let LocalVSIX = VSIXPathFromArgs(&Args).filter(|Path| {
		Path.extension().and_then(|Value| Value.to_str()) == Some("vsix")
	});

	let (VSIXPath, RequestedPlatform) = match LocalVSIX {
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

						return Store::Discard::Ack(
							Store::Discard::Reason::New(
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
				crate::ExtensionManagement::Gallery::Download_With_Options(
					&Identifier,
					&Version,
					&TargetPlatform,
					&Options,
				)
				.await?;

			let Path = VSIXPathFromArgs(&[URI]).ok_or_else(|| {
				String::from(
					"extensions:install: gallery download returned no VSIX path",
				)
			})?;

			let Platform = match TargetPlatform.trim().to_lowercase().as_str() {
				"" | "universal" | "undefined" | "unknown" => None,

				_ => Some(TargetPlatform),
			};

			(Path, Platform)
		},
	};

	if let Some(Expected) = &ExpectedChecksum {
		VSIXInstaller::Verify_SHA256(&VSIXPath, Expected).map_err(|Error| {
			format!("extensions:install checksum verification failed: {Error}")
		})?;
	}

	if Requests_Signature_Verification(&Args) {
		VSIXInstaller::Verify_Signature(&VSIXPath).map_err(|Error| {
			format!(
				"extensions:install signature verification refused: {Error}"
			)
		})?;
	}

	let InstallRoot = UserExtensionDirectory();

	let Joined = M!(tokio::task::spawn_blocking(move || {
		VSIXInstaller::InstallVSIX_WithPlatform(
			&VSIXPath,

			&InstallRoot,

			RequestedPlatform.as_deref(),
		)
	})
	.await
	|> Context("extensions:install join error"))?;

	let mut Outcome = M!(Joined |> Context("extensions:install failed"))?;

	// Overlay persisted metadata (pinned, preRelease, scopes, ...) so the
	// returned envelope agrees with the next `extensions:getInstalled` read.
	crate::ExtensionManagement::Enablement::Metadata::Apply(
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
			crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationPath(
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
					VSIXInstaller::UninstallExtension(
						&Previous_Path_For_Blocking,
					)
				})
				.await;
			}
		}

		// A case-different scanner key would otherwise leave two entries for
		// one identifier in the registry.
		if Previous_Key != Outcome.Identifier {
			Runtime
				.Environment
				.ApplicationState
				.Extension
				.ScannedExtensions
				.Remove(&Previous_Key);
		}
	}

	Runtime
		.Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.AddOrUpdate(Outcome.Identifier.clone(), Outcome.Description.clone());

	// Invalidate the cached `extensions:getInstalled` responses so the next
	// read reflects the freshly installed extension.
	crate::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled::BumpScanGeneration();

	let Descriptor =
		serde_json::to_value(&Outcome.Description).unwrap_or(Value::Null);

	NotifyCocoonDeltaExtensions(
		vec![Descriptor.clone()],
		Vec::new(),
		Runtime.Environment.KnownLanguageIds(),
	);

	match ApplicationHandle.emit(
		"sky://extensions/installed",
		json!({
			"identifier": Outcome.Identifier,
			"location": crate::IPC::URIComponents::FromFilePath::URL(
				&Outcome.InstalledAt,
			),
			"version": Outcome.Version,
		}),
	) {
		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: failed to emit sky://extensions/installed: {}",
				Error
			);
		},

		Ok(_) => {},
	}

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
		|| crate::ExtensionManagement::Gallery::Is_PreRelease(
			&Description.Version,
		);

	let Source =
		Description.Source.clone().unwrap_or_else(|| "vsix".to_string());

	let PublisherId = Description
		.PublisherId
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
		"manifest": Descriptor,
		"pinned": Description.Pinned,
		"preRelease": Description.PreRelease,
		"private": false,
		"publisherId": PublisherId,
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

	Ok(Envelope)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// Signature requests are recognised from either flag or a non-empty
	/// signature field.
	#[test]
	fn recognises_signature_verification_requests() {
		assert!(!Requests_Signature_Verification(&[]));

		assert!(!Requests_Signature_Verification(&[json!({})]));

		assert!(Requests_Signature_Verification(&[json!({
			"verifySignature": true
		})]));

		assert!(Requests_Signature_Verification(&[json!({
			"signatureVerification": true
		})]));

		assert!(Requests_Signature_Verification(&[json!({
			"signature": "abc"
		})]));

		assert!(Requests_Signature_Verification(&[json!({
			"signature": { "algorithm": "rsa" }
		})]));

		assert!(!Requests_Signature_Verification(&[json!({
			"signature": "  "
		})]));

		assert!(!Requests_Signature_Verification(&[json!({
			"signature": {}
		})]));
	}
}
