//! # Mountain::IPC::WindServiceHandlers::Extension::ExtensionInstall: `extensions:install` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Runtime, Args) -> Result<Value, String>`: installs
//!   the local `.vsix` named by `Args[0]` into the user extension directory,
//!   records it in `ScannedExtensions`, bumps the `getInstalled` scan
//!   generation, notifies Cocoon of the delta, emits
//!   `sky://extensions/installed` and answers the `ILocalExtension` envelope.
//! - `MUST` return the envelope with a `$mid: 1` location built by
//!   `URIFromFilePath`.
//! - Refuses a missing/non-file argument or a non-`.vsix` path with a `null`
//!   no-op, and join/install failures with error strings (mechanism: `Result`,
//!   `match`).
//!
//! ## Limits
//!
//! - Does not download a VSIX or install from the gallery.
//! - Emit failures are logged and do not fail the install.

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

use crate::{
	ExtensionManagement::VsixInstaller,
	IPC::{
		URIComponents::FromFilePath::Fn as URIFromFilePath,
		WindServiceHandlers::Extension::{
			NotifyCocoonDeltaExtensions::Fn as NotifyCocoonDeltaExtensions,
			UserExtensionDirectory::Fn as UserExtensionDirectory,
			VsixPathFromArgs::Fn as VsixPathFromArgs,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Installs a local VSIX and answers its `ILocalExtension` envelope.
///
/// # Errors
///
/// Returns an error string when the blocking install task fails to join or
/// `VsixInstaller::InstallVsix` fails.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	Runtime:Arc<ApplicationRunTime>,

	Args:Vec<Value>,
) -> Result<Value, String> {

	let OTELStart = crate::IPC::DevLog::NowNano::Fn();

	let VsixPath = M!(Take_Some_Or(VsixPathFromArgs(&Args), Path, {
		dev_log!(
			"extensions",

			"extensions:install no-op: Arguments[0] missing or non-file URI"
		);

		otel_span!("extensions:install:noop-missing-arg", OTELStart);

		return Store::Discard::Ack(Store::Discard::Reason::New(
			"Extension:ExtensionInstall",
		));
	}));

	if VsixPath.extension().and_then(|Value| Value.to_str()) != Some("vsix") {
		dev_log!(
			"extensions",

			"extensions:install no-op: {} is not a .vsix",

			VsixPath.display()
		);

		otel_span!("extensions:install:noop-not-vsix", OTELStart);

		return Store::Discard::Ack(Store::Discard::Reason::New(
			"Extension:ExtensionInstall",
		));
	}

	let InstallRoot = UserExtensionDirectory();

	let Joined = M!(tokio::task::spawn_blocking(move || {
		VsixInstaller::InstallVsix(&VsixPath, &InstallRoot)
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
			"location": Outcome.InstalledAt.to_string_lossy(),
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
