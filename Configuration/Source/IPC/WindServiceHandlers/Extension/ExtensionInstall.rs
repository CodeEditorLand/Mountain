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
//! - Refuses a missing/non-file argument that is not a gallery identifier or a
//!   non-`.vsix` path that is not a gallery identifier with a `null` no-op, and
//!   gallery-download, join/install failures with error strings (mechanism:
//!   `Result`, `match`).
//!
//! ## Limits
//!
//! - Gallery downloads come from the registry through `Gallery::Download`,
//!   which verifies no checksum or signature and leaves the cached VSIX under
//!   `<FiddeeRoot>/cache/extensions/`.
//! - The `targetPlatform` field of an identifier object is accepted but
//!   ignored; the registry resolves the download asset.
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

/// The gallery identifier and optional version named by `Args[0]`: a
/// `publisher.name` string or an object with `id` (or `identifier.id`) and
/// `version`. Returns `None` for a local path, a `file:` URI or a `.vsix`.
fn Gallery_Target(Args:&[Value]) -> Option<(String, String)> {

	let First = Args.first()?;

	let (Identifier, Version) = match First {
		Value::String(Text) => (Text.trim().to_string(), String::new()),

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

			(Identifier, Version)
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

	Some((Identifier, Version))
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

	let LocalVSIX = VSIXPathFromArgs(&Args).filter(|Path| {
		Path.extension().and_then(|Value| Value.to_str()) == Some("vsix")
	});

	let VSIXPath = match LocalVSIX {
		Some(Path) => Path,

		None => {
			let (Identifier, Version) = match Gallery_Target(&Args) {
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

					return Store::Discard::Ack(Store::Discard::Reason::New(
						"Extension:ExtensionInstall",
					));
				},
			};

			dev_log!(
				"extensions",

				"extensions:install gallery: {} @ {}",

				Identifier,

				match Version.is_empty() {
					true => "latest",

					false => Version.as_str(),
				}
			);

			let URI = crate::ExtensionManagement::Gallery::Download(
				&Identifier,

				&Version,
			)
			.await?;

			VSIXPathFromArgs(&[URI]).ok_or_else(|| {
				String::from(
					"extensions:install: gallery download returned no VSIX path",
				)
			})?
		},
	};

	let InstallRoot = UserExtensionDirectory();

	let Joined = M!(tokio::task::spawn_blocking(move || {
		VSIXInstaller::InstallVSIX(&VSIXPath, &InstallRoot)
	})
	.await
	|> Context("extensions:install join error"))?;

	let Outcome = M!(Joined |> Context("extensions:install failed"))?;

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

	NotifyCocoonDeltaExtensions(vec![Descriptor.clone()], Vec::new());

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
	Ok(json!({
		"forceAutoUpdate": false,
		"hasPreReleaseVersion": false,
		"identifier": { "id": Outcome.Identifier },
		"isApplicationScoped": false,
		"isBuiltin": false,
		"isMachineScoped": false,
		"isPreReleaseVersion": false,
		"isValid": true,
		"isWorkspaceScoped": false,
		"location": URIFromFilePath(Outcome.InstalledAt.to_string_lossy()),
		"manifest": Descriptor,
		"pinned": false,
		"preRelease": false,
		"private": false,
		"publisherId": null,
		"size": 0,
		"source": "vsix",
		"targetPlatform": "undefined",
		"type": 1,
		"updated": false,
		"validations": [],
	}))
}
