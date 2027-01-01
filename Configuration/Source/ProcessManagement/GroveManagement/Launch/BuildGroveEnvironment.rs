//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::BuildGroveEnvironment: build Grove environment

use std::collections::HashMap;

use std::path::PathBuf;

use std::sync::Arc;

use tauri::AppHandle;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Builds the Grove subprocess environment map.
pub fn Fn(
    ApplicationHandle: &AppHandle,

    ScanPaths: &[PathBuf],
) -> HashMap<String, String> {

    let mut Env = HashMap::new();

    // LAND_GROVE_RPC_PORT for the Grove gRPC server
    Env.insert(
        "LAND_GROVE_RPC_PORT".to_string(),

        crate::ProcessManagement::GroveManagement::Contract::GrovegRPCPort.to_string(),
    );

    // LAND_GROVE_LISTEN_ADDRESS for the Grove host server
    Env.insert(
        "LAND_GROVE_LISTEN_ADDRESS".to_string(),

        crate::ProcessManagement::GroveManagement::Contract::GroveListenAddress.to_string(),
    );

    // Extension scan paths
    Env.insert(
        "LAND_EXTENSION_SCAN_PATHS".to_string(),

        ScanPaths
            .iter()
            .map(|P| P.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";"),
    );

    // User data directory for init data
    if let Ok(UserdataDir) = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(ApplicationHandle) {
        Env.insert("LAND_USERDATA_DIR".to_string(), UserdataDir.to_string_lossy().to_string());
    }

    // Grove binary path will be added by caller

    Env
}
