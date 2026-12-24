//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::ScanAndPopulateExtensions::ScanExtensionsWithRecovery: ScanExtensionsWithRecovery

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use Common::Error::Common as Error_Common;
use serde_json::Value;
use serde_json::json;
use tauri::AppHandle;
use tauri::Emitter;
use tauri::Manager;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::ExtensionManagement;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::Fn::Fn as NotifyCocoonDeltaExtensions;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration::Fn as BumpScanGeneration;
use crate::RunTime::ApplicationRunTime::Struct;
use crate::dev_log;
use crate::ApplicationState::Internal::ExtensionScanner::ScanAndPopulateExtensions::Fn as ScanAndPopulateExtensions;

/// Retries `Fn` once on failure.
///
/// # Errors
///
/// Returns the second `Fn` result; the current `Fn` never returns `Err`, so
/// the retry is dormant.
pub(crate) async fn Fn(
	ApplicationHandle:AppHandle,

	State:&crate::ApplicationState::State::ExtensionState::State::Struct,
) -> Result<(), Error_Common::Enum> {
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
