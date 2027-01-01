//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::ScanAndPopulateExtensions::ScanExtensionsWithRecovery: ScanExtensionsWithRecovery

/// Retries `Fn` once on failure.
///
/// # Errors
///
/// Returns the second `Fn` result; the current `Fn` never returns `Err`, so
/// the retry is dormant.
pub(crate) async fn Fn(
	ApplicationHandle:AppHandle,

	State:&crate::ApplicationState::State::ExtensionState::State::ExtensionStateStateRow,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[ExtensionScanner] Starting robust extension scan..."
	);

	match ScanAndPopulateExtensions(ApplicationHandle.clone(), State).await {
		Ok(()) => {
			dev_log!(
				"extensions",

				"[ExtensionScanner] Robust scan completed successfully"
			);

			Ok(())
		},

		Err(Error) => {
			dev_log!(
				"extensions",

				"error: [ExtensionScanner] Scan failed: {}; retrying once",

				Error
			);

			ScanAndPopulateExtensions(ApplicationHandle, State).await
		},
	}
}

use std::{path::PathBuf, sync::Arc};

use Common::Error::Common as Error_Common;

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager};

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		Internal::ExtensionScanner::ScanAndPopulateExtensions::Fn as ScanAndPopulateExtensions,
	},
	ExtensionManagement,
	IPC::WindServiceHandlers::ExtensionManagement::{
		Extension::NotifyCocoonDeltaExtensions::Fn::Fn as NotifyCocoonDeltaExtensions,
		Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn as BumpScanGeneration,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime,
	dev_log,
};

