//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::ResolveGroveBinary: resolve Grove binary

use std::path::PathBuf;

use tauri::AppHandle;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Resolved Grove binary with source information.
pub struct ResolvedGroveBinary {

    pub Path: PathBuf,

    pub Source: GroveBinarySource,
}

/// Source of the Grove binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroveBinarySource {

    /// Built from workspace (Target/debug or Target/release)
    Workspace,

    /// Overridden via PICK environment variable
    Override,

    /// Found in PATH
    Path,
}

impl GroveBinarySource {

    pub fn AsLabel(&self) -> &'static str {
        match self {
            Self::Workspace => "workspace",

            Self::Override => "override",

            Self::Path => "PATH",
        }
    }
}

/// Resolves the Grove binary path.
pub fn Fn(ApplicationHandle: &AppHandle) -> ResolvedGroveBinary {

    // Check for PICK override first
    if let Ok(PickPath) = std::env::var("PICK") {
        let Path = PathBuf::from(&PickPath);

        if Path.exists() {
            dev_log!(
                "grove",

                "[GroveManagement] Using Grove binary from PICK: {}",

                Path.display()
            );

            return ResolvedGroveBinary {
                Path,

                Source: GroveBinarySource::Override,
            };
        }
    }

    // Try to find Grove in the workspace Target directory
    // The Grove binary is built as part of the Cargo workspace
    let ManifestDir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let WorkspaceRoot = ManifestDir.parent().unwrap().parent().unwrap().parent().unwrap();

    // Try release first, then debug
    for Profile in ["release", "debug"] {
        let Candidate = WorkspaceRoot
            .join("Target")
            .join(Profile)
            .join("Grove");

        if Candidate.exists() {
            dev_log!(
                "grove",

                "[GroveManagement] Found Grove binary in workspace: {}",

                Candidate.display()
            );

            return ResolvedGroveBinary {
                Path: Candidate,

                Source: GroveBinarySource::Workspace,
            };
        }
    }

    // Fall back to PATH lookup
    if let Ok(Path) = which::which("Grove") {
        dev_log!(
            "grove",

            "[GroveManagement] Found Grove binary in PATH: {}",

            Path.display()
        );

        return ResolvedGroveBinary {
            Path,

            Source: GroveBinarySource::Path,
        };
    }

    // Last resort: return a default path (will fail at spawn time with a clear error)
    dev_log!(
        "grove",

        "[GroveManagement] Grove binary not found; will fail at spawn"
    );

    ResolvedGroveBinary {
        Path: PathBuf::from("Grove"),

        Source: GroveBinarySource::Path,
    }
}

use std::env;
