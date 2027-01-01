//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionUninstall: `extensions:uninstall` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Runtime, Args) -> Result<Value, String>`: removes
//!   the installed extension directory named by `Args[0]` (a bare string, `{ id
//!   }`, or an `ILocalExtension` envelope with `identifier.id`, also wrapped in
//!   `{ extension }`), drops its registry entry, bumps the `getInstalled` scan
//!   generation, notifies Cocoon of the removal, emits
//!   `sky://extensions/uninstalled`, drops any persisted extension metadata
//!   (`pinned`, `preRelease`, ...) and the process-local
//!   `FeatureState::ExtensionMetadata` overlay for the identifier, and answers
//!   `true`.
//! - The directory is read through `ExtensionDescriptionStateDTO::LocationPath`,
//!   which accepts the canonical `file://` URL string and legacy
//!   `{ path }`/`{ external }` objects on every platform.
//! - Refuses a missing identifier with a `null` no-op, and uninstall/join
//!   failures with error strings (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - A missing registry entry still removes the id and answers `true`; no
//!   directory is deleted.
//! - Emit failures are logged and do not fail the uninstall.

/// Uninstalls the extension named by `Args[0]` and answers `true`.
///
/// # Errors
///
/// Returns an error string when the blocking uninstall task fails to join or
/// `VSIXInstaller::UninstallExtension` fails.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Runtime: Arc<ApplicationRunTime>,

	Args: Vec<Value>,
) -> Result<Value, String> {
	let OTelStart = crate::IPC::DevLog::NowNano::Fn();

	let Identifier = match Args.first().and_then(|Each| {
		crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Identity::ID_From_Value::Fn(
			Each,
		)
	}) {
		Some(Value) => Value,

		None => {
			dev_log!(
				"extensions",

				"extensions:uninstall no-op: Arguments[0] missing identifier"
			);

			otel_span!(
				Common::Generated::TelemetrySchema::Event::ExtensionsUninstallNoopMissingID.ID(),

				OTelStart
			);

			return Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Extension:ExtensionUninstall",
			));
		},
	};

	let Scanned =
		&Runtime.Environment.ApplicationState.Extension.ScannedExtensions;

	let (Registry_Key, Descriptor) = match Scanned.Get(&Identifier) {
		Some(Description) => (Identifier.clone(), Some(Description)),

		None => {
			match Scanned
				.GetAll()
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(&Identifier))
			{
				Some((Key, Description)) => (Key, Some(Description)),

				None => (Identifier.clone(), None),
			}
		},
	};

	let InstallDirectory = Descriptor.as_ref().and_then(|Description| {
		crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath::Fn(
			&Description.ExtensionLocation,
		)
	});

	match InstallDirectory.clone() {
		Some(Directory) => {
			let DirectoryForBlocking = Directory.clone();

			Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || {
					VSIXInstaller::Install::UninstallExtension::Fn(
						&DirectoryForBlocking,
					)
				},
			)
			.await
			.await
			.map_err(|Error| {
				format!("extensions:uninstall join error: {}", Error)
			})?
			.map_err(|Error| {
				format!("extensions:uninstall failed: {}", Error)
			})?;
		},

		None => {},
	}

	let RemovedDescriptor = Descriptor
		.as_ref()
		.map(|Description| {
			serde_json::to_value(Description).unwrap_or(Value::Null)
		})
		.unwrap_or(Value::Null);

	#[cfg(not(feature = "ReactorExtensionState"))]
	Scanned.Remove(&Registry_Key);

	#[cfg(feature = "ReactorExtensionState")]
	Scanned.Remove(&Registry_Key).await;

	// Drop persisted metadata so a later install of the same identifier does
	// not inherit stale pinned/preRelease/targetPlatform state.
	crate::ExtensionManagement::Enablement::Metadata::Record::Remove::Fn(
		&Identifier,
	);

	// Drop the process-local metadata overlay too; otherwise the next
	// `extensions:getInstalled` keeps overlaying the uninstalled extension's
	// pinned/preRelease fields from memory.
	#[cfg(not(feature = "ReactorExtensionMetadata"))]
	let _ =
		crate::ApplicationState::State::FeatureState::ExtensionMetadata::Remove::Fn(
			&Identifier,
		);

	#[cfg(feature = "ReactorExtensionMetadata")]
	let _ =
		crate::ApplicationState::State::FeatureState::ExtensionMetadata::Remove::Fn(
			&Identifier,
		)
		.await;

	if Registry_Key != Identifier {
		crate::ExtensionManagement::Enablement::Metadata::Record::Remove::Fn(
			&Registry_Key,
		);

		#[cfg(not(feature = "ReactorExtensionMetadata"))]
		let _ = crate::ApplicationState::State::FeatureState::ExtensionMetadata::Remove::Fn(
			&Registry_Key,
		);

		#[cfg(feature = "ReactorExtensionMetadata")]
		let _ = crate::ApplicationState::State::FeatureState::ExtensionMetadata::Remove::Fn(
			&Registry_Key,
		)
		.await;
	}

	// Invalidate the cached `extensions:getInstalled` responses so the next
	// read no longer lists the removed extension.
	crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn();

	if !RemovedDescriptor.is_null() {
		NotifyCocoonDeltaExtensions(
			Vec::new(),
			vec![RemovedDescriptor],
			Runtime.Environment.KnownLanguageIDs(),
		);
	}

	// Echo the `profileLocation` the renderer sent in uninstall options so
	// `ProfileAwareExtensionManagementChannelClient.filterEvent` accepts the
	// event for the current profile instead of dropping it.
	let ProfileLocation = Args
		.get(1)
		.and_then(|Options| Options.get("profileLocation"))
		.filter(|Location| Location.is_object())
		.cloned();

	let mut EventPayload = json!({
		"identifier": Identifier,
		"location": InstallDirectory.as_ref().map(|Directory| {
			crate::VSCode::base::common::uri::URI::file::URL::Fn(Directory)
		}),
	});

	if let Some(Location) = ProfileLocation {
		EventPayload["profileLocation"] = Location;
	}

	match ApplicationHandle.emit("sky://extensions/uninstalled", EventPayload) {
		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: failed to emit sky://extensions/uninstalled: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	dev_log!("extensions", "extensions:uninstall succeeded: {}", Identifier);

	otel_span!(
		Common::Generated::TelemetrySchema::Event::ExtensionsUninstallOK.ID(),

		OTelStart,

		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::ExtensionIdentifier,

			Identifier.as_str()
		)]
	);

	Ok(Value::Bool(true))
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

use crate::{
	ExtensionManagement::VSIXInstaller,
	IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::Fn::Fn as NotifyCocoonDeltaExtensions,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
