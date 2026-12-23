//! # LibraryMountain::Library: native backend for Land
//!
//! ## Contract
//!
//! - Crate root: declares `Template`, `Assembly`, `IPC`, `Track`,
//!   `ApplicationState`, `Environment`, `RunTime`, `Vine`, `RPC`, `Wiring`,
//!   `ProcessManagement`, `FileSystem`, `ExtensionManagement`, `Command`,
//!   `Editor`, `Workspace`, `LandFixTier`, `Binary`, `Shim`, `Surface`, `Path`,
//!   `VSCode`, `VSCodeAPI` and the feature-gated `Generated`/`Override` trees;
//!   owns `main`.
//! - `main()`: calls `Binary::Main::Entry::Fn` and starts the application.
//! - `Script!`: includes one compiled script from `OUT_DIR/<Path>.js` (the
//!   build's esbuild output).
//! - `MUST` keep the crate-wide `allow` list so PascalCase and `match` control
//!   flow compile without per-file attributes.
//!
//! ## Limits
//!
//! - Nothing at this level beyond `main`: declaration file; the children own
//!   each subsystem.
//!
//! Because: `main` is retained here so an embedder can start Mountain without
//! defining a binary entry point; `Source/Main.rs` is the separate binary root.
//!
//! Crate root: this file declares modules and owns the `main` entry.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

// Core Infrastructure

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

/// Crate-specific lexemes for Mountain's parameter extraction.
#[macro_use]
pub mod Template;

/// The parser tree and the dispatch.
pub mod CLI;

/// The Mountain Element's Composite assembly: materials, divisions and
/// provided capabilities.
pub mod Assembly;

/// Standardized cfg-gated instrumentation: `debug_log!`,
/// `ResearchPreview!`, `otel_span!` and `otel_event!`.
#[macro_use]
pub mod Diagnostics;

/// Centralized, thread-safe application state managed by Tauri.
#[macro_use]
pub mod IPC;

/// Central request dispatcher routing commands into typed `Action::Struct`s.
#[macro_use]
pub mod Track;

/// Shared thread-safe application state machine: DTOs, state and internals.
pub mod ApplicationState;

/// Capability providers: file system, process, terminal, and extension host.
pub mod Environment;

/// Effect execution engine that drives `Action::Struct` pipelines.
pub mod RunTime;

// Communication

/// gRPC server and client for Cocoon extension host communication.
pub mod Vine;

/// gRPC services exposed to the Cocoon extension host and other peers.
pub mod RPC;

/// Mountain-local `$executeCommand` wiring graph declaration: tile, RPC
/// family/dispatch, generated RPC tables, generated `Surface` contract and the
/// `Water_Generated` feature gate (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Wiring;

/// Atlas manifest for the Mountain wiring graph.
pub mod AtlasManifest;

// Services

/// Sidecar process lifecycle: launch, monitor, and restart.
pub mod ProcessManagement;

/// Native TreeView provider for the File Explorer.
pub mod FileSystem;

/// Extension discovery, scanning, and activation.
pub mod ExtensionManagement;

// Commands

/// Native command handlers for file, edit, view, and terminal operations.
pub mod Command;

/// Native editor primitives realised from the Editor projection.
pub mod Editor;

/// `.code-workspace` file parsing and multi-root workspace support.
pub mod Workspace;

/// Emits a single ISO-timestamped boot banner listing all compiled-in tier
/// values.
pub mod LandFixTier;

/// Binary entry points for desktop and mobile builds.
pub mod Binary;

/// Engine-level interception layer (gated behind TierShim env var).
pub mod Shim;

/// Derived tables, each a store and a walker.
pub mod Surface;

/// The Rest-fact tables as generic row sets: `FactTable` and its
/// `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle`,
/// `EffectClaims`, `Freezes`, `Commands`, `Environment` and `Terminals`
/// implementations.
pub mod FactTable;

/// The owner-named tree path scheme: surface id, manual file, generated file,
/// override file and tile id derived in one place.
pub mod Path;

/// The manual tile registry: dispatches a surface to its manual tile before
/// Override and Generated (`Water_Generated`).
pub mod Tile;

/// The Water surface layers as generic row sets: `TileSet` and its `Manual`,
/// `RPC`, `Override` and `Generated` implementations plus the `First`
/// precedence lookup.
pub mod TileSet;

/// The build-organization Route record: presets, profile/overlay mappings,
/// invariants and route branches.
pub mod Route;

/// The product-plane boundary gate: no research keys, driver crates or local
/// classification ledgers in the product build (`Water_Generated`).
pub mod Boundary;

/// The generic `Passthrough` relay tile: forwards any generated `Passthrough`
/// row to Cocoon over Vine (`Water_Generated`).
pub mod Relay;

/// Manual VS Code module/symbol surfaces: one file per surface under
/// `Configuration/Source/VSCode/<module-path>/<Symbol>/<member>.rs`.
pub mod VSCode;

/// Manual `VSCodeAPI` tiles: one file per surface under
/// `Configuration/Source/VSCodeAPI/<namespace>/<member>.rs`, implementing the
/// generated `Surface` contract by borrowing the existing Mountain handler.
pub mod VSCodeAPI {
	/// `authentication` namespace tiles.
	pub mod authentication {
		/// `VSCodeAPI/authentication/getAccounts` tile.
		#[path = "getAccounts.rs"]
		pub mod getAccounts;

		/// `VSCodeAPI/authentication/getSession` tile.
		#[path = "getSession.rs"]
		pub mod getSession;
	}

	/// `commands` namespace tiles.
	pub mod commands {
		/// `VSCodeAPI/commands/executeCommand` tile.
		#[path = "executeCommand.rs"]
		pub mod executeCommand;

		/// `VSCodeAPI/commands/getCommands` tile.
		#[path = "getCommands.rs"]
		pub mod getCommands;
	}

	/// `debug` namespace tiles.
	pub mod debug {
		/// `VSCodeAPI/debug/breakpoints` tile.
		#[path = "breakpoints.rs"]
		pub mod breakpoints;
	}

	/// `env` namespace tiles.
	pub mod env {
		/// `VSCodeAPI/env/appHost` tile.
		#[path = "appHost.rs"]
		pub mod appHost;

		/// `VSCodeAPI/env/appName` tile.
		#[path = "appName.rs"]
		pub mod appName;

		/// `VSCodeAPI/env/appRoot` tile.
		#[path = "appRoot.rs"]
		pub mod appRoot;

		/// `VSCodeAPI/env/asExternalUri` tile.
		#[path = "asExternalUri.rs"]
		pub mod asExternalUri;

		/// `VSCodeAPI/env/isAppPortable` tile.
		#[path = "isAppPortable.rs"]
		pub mod isAppPortable;

		/// `VSCodeAPI/env/language` tile.
		#[path = "language.rs"]
		pub mod language;

		/// `VSCodeAPI/env/logLevel` tile.
		#[path = "logLevel.rs"]
		pub mod logLevel;

		/// `VSCodeAPI/env/machineId` tile.
		#[path = "machineId.rs"]
		pub mod machineId;

		/// `VSCodeAPI/env/remoteName` tile.
		#[path = "remoteName.rs"]
		pub mod remoteName;

		/// `VSCodeAPI/env/sessionId` tile.
		#[path = "sessionId.rs"]
		pub mod sessionId;

		/// `VSCodeAPI/env/shell` tile.
		#[path = "shell.rs"]
		pub mod shell;

		/// `VSCodeAPI/env/uiKind` tile.
		#[path = "uiKind.rs"]
		pub mod uiKind;

		/// `VSCodeAPI/env/uriScheme` tile.
		#[path = "uriScheme.rs"]
		pub mod uriScheme;
	}

	/// `extensions` namespace tiles.
	pub mod extensions {
		/// `VSCodeAPI/extensions/all` tile.
		#[path = "all.rs"]
		pub mod all;
	}

	/// `languages` namespace tiles.
	pub mod languages {
		/// `VSCodeAPI/languages/setLanguageConfiguration` tile.
		#[path = "setLanguageConfiguration.rs"]
		pub mod setLanguageConfiguration;

		/// `VSCodeAPI/languages/setTextDocumentLanguage` tile.
		#[path = "setTextDocumentLanguage.rs"]
		pub mod setTextDocumentLanguage;
	}

	/// `scm` namespace tiles.
	pub mod scm {
		/// `VSCodeAPI/scm/createSourceControl` tile.
		#[path = "createSourceControl.rs"]
		pub mod createSourceControl;
	}

	/// `tasks` namespace tiles.
	pub mod tasks {
		/// `VSCodeAPI/tasks/taskExecutions` tile.
		#[path = "taskExecutions.rs"]
		pub mod taskExecutions;
	}

	/// `window` namespace tiles.
	pub mod window {
		/// `VSCodeAPI/window/createOutputChannel` tile.
		#[path = "createOutputChannel.rs"]
		pub mod createOutputChannel;

		/// `VSCodeAPI/window/createTreeView` tile.
		#[path = "createTreeView.rs"]
		pub mod createTreeView;

		/// `VSCodeAPI/window/createWebviewPanel` tile.
		#[path = "createWebviewPanel.rs"]
		pub mod createWebviewPanel;

		/// `VSCodeAPI/window/showErrorMessage` tile.
		#[path = "showErrorMessage.rs"]
		pub mod showErrorMessage;

		/// `VSCodeAPI/window/showInformationMessage` tile.
		#[path = "showInformationMessage.rs"]
		pub mod showInformationMessage;

		/// `VSCodeAPI/window/showInputBox` tile.
		#[path = "showInputBox.rs"]
		pub mod showInputBox;

		/// `VSCodeAPI/window/showNotebookDocument` tile.
		#[path = "showNotebookDocument.rs"]
		pub mod showNotebookDocument;

		/// `VSCodeAPI/window/showOpenDialog` tile.
		#[path = "showOpenDialog.rs"]
		pub mod showOpenDialog;

		/// `VSCodeAPI/window/showQuickPick` tile.
		#[path = "showQuickPick.rs"]
		pub mod showQuickPick;

		/// `VSCodeAPI/window/showSaveDialog` tile.
		#[path = "showSaveDialog.rs"]
		pub mod showSaveDialog;

		/// `VSCodeAPI/window/showTextDocument` tile.
		#[path = "showTextDocument.rs"]
		pub mod showTextDocument;

		/// `VSCodeAPI/window/showWarningMessage` tile.
		#[path = "showWarningMessage.rs"]
		pub mod showWarningMessage;

		/// `VSCodeAPI/window/showWorkspaceFolderPick` tile.
		#[path = "showWorkspaceFolderPick.rs"]
		pub mod showWorkspaceFolderPick;

		/// `VSCodeAPI/window/withProgress` tile.
		#[path = "withProgress.rs"]
		pub mod withProgress;
	}

	/// `workspace` namespace tiles.
	pub mod workspace {
		/// `VSCodeAPI/workspace/applyEdit` tile.
		#[path = "applyEdit.rs"]
		pub mod applyEdit;

		/// `VSCodeAPI/workspace/findFiles` tile.
		#[path = "findFiles.rs"]
		pub mod findFiles;

		/// `VSCodeAPI/workspace/getConfiguration` tile.
		#[path = "getConfiguration.rs"]
		pub mod getConfiguration;

		/// `VSCodeAPI/workspace/isTrusted` tile.
		#[path = "isTrusted.rs"]
		pub mod isTrusted;

		/// `VSCodeAPI/workspace/name` tile.
		#[path = "name.rs"]
		pub mod name;

		/// `VSCodeAPI/workspace/openTextDocument` tile.
		#[path = "openTextDocument.rs"]
		pub mod openTextDocument;

		/// `VSCodeAPI/workspace/rootPath` tile.
		#[path = "rootPath.rs"]
		pub mod rootPath;

		/// `VSCodeAPI/workspace/save` tile.
		#[path = "save.rs"]
		pub mod save;

		/// `VSCodeAPI/workspace/saveAll` tile.
		#[path = "saveAll.rs"]
		pub mod saveAll;

		/// `VSCodeAPI/workspace/updateWorkspaceFolders` tile.
		#[path = "updateWorkspaceFolders.rs"]
		pub mod updateWorkspaceFolders;

		/// `VSCodeAPI/workspace/workspaceFile` tile.
		#[path = "workspaceFile.rs"]
		pub mod workspaceFile;

		/// `VSCodeAPI/workspace/workspaceFolders` tile.
		#[path = "workspaceFolders.rs"]
		pub mod workspaceFolders;
	}
}

/// Manual `ExtHostRPC` tiles: one file per shape/method surface under
/// `Configuration/Source/ExtHostRPC/<Shape>/<method>.rs`.
pub mod ExtHostRPC {
	/// `MainThreadCommandsShape` RPC tiles.
	pub mod MainThreadCommandsShape {
		/// `ExtHostRPC/MainThreadCommandsShape/$executeCommand` tile.
		#[path = "$executeCommand.rs"]
		pub mod executeCommand;
	}
}

/// Rest-fact tables compiled into the binary (each one `include!`d from
/// `Configuration/Generated/Rest/`): `AgentDirectories` (`promptLocations`),
/// `Constants` (`constants`), `TauriConfig` (`tauriConfig`), `Lifecycle`
/// (`lifecyclePhase`) and `EffectClaims` (`effectClaims`). Grouped here so the
/// crate root's module list stays the layer order; the same names are
/// re-exported at the crate root.
pub mod Tables {
	/// Agent and prompt directories reflected by the build from Rest's
	/// `promptLocations` fact
	/// (`Configuration/Generated/Rest/AgentDirectories.rs`).
	pub mod AgentDirectories {
		include!("../Generated/Rest/AgentDirectories.rs");
	}

	/// Upstream constants reflected by the build from Rest's `constants` fact
	/// (`Configuration/Generated/Rest/Constants.rs`).
	pub mod Constants {
		include!("../Generated/Rest/Constants.rs");
	}

	/// Tauri configuration values reflected by the build from Rest's
	/// `tauriConfig` fact (`Configuration/Generated/Rest/TauriConfig.rs`).
	pub mod TauriConfig {
		include!("../Generated/Rest/TauriConfig.rs");
	}

	/// Upstream lifecycle phases reflected by the build from Rest's
	/// `lifecyclePhase` fact (`Configuration/Generated/Rest/Lifecycle.rs`).
	pub mod Lifecycle {
		include!("../Generated/Rest/Lifecycle.rs");
	}

	/// Effect claim table derived by the build from Rest's `effectClaims` fact
	/// (`Configuration/Generated/Rest/EffectClaims.rs`).
	pub mod EffectClaims {
		include!("../Generated/Rest/EffectClaims.rs");
	}

	/// Visits every row of a Rest-fact table generically
	/// (`FactTable::Walk`).
	pub fn Walk<Table:crate::FactTable::FactTable>(
		Visit:impl FnMut(&'static Table::Row),
	) {
		crate::FactTable::Walk::<Table>(Visit);
	}

	/// Returns the first row of a Rest-fact table whose key equals `Key`
	/// (`FactTable::Find`).
	pub fn Find<Table:crate::FactTable::FactTable>(
		Key:&str,
		Key_Of:impl Fn(&'static Table::Row) -> &'static str,
	) -> Option<&'static Table::Row> {
		crate::FactTable::Find::<Table>(Key, Key_Of)
	}
}

pub use Tables::{
	AgentDirectories,
	Constants,
	EffectClaims,
	Lifecycle,
	TauriConfig,
};

/// Water-generated tile tree (`Configuration/Generated/Water/`, written by
/// `Water Emit --Mountain <MountainRoot> --WaterDir <water-dir>`): one module
/// per mapped surface with `TILE`/`SURFACE`/`MATCH` consts, plus `Matrix::TILE`
/// (the active `(tile, candidate, match)` table). Gated behind
/// `Water_Generated`: Water owns the tree, and the default build compiles
/// without it.
#[cfg(feature = "Water_Generated")]
pub mod Generated {
	use Common::LanguageFeature::DTO::ProviderType;

	// Included as a module file because Water emits inner doc comments at its
	// top; `include!` rejects those after the module opening brace.
	#[path = "../../Generated/Water/Module.rs"]
	pub mod Index;

	// Generated `ProviderType` -> VS Code surface map
	// (`Configuration/Generated/Water/ILanguageFeaturesService.rs`).
	include!("../Generated/Water/ILanguageFeaturesService.rs");

	/// Active tile table emitted by Water
	/// (`Configuration/Generated/Water/Matrix.rs`).
	pub mod Matrix {
		include!("../Generated/Water/Matrix.rs");
	}

	/// Generated RPC handler, method, dispatch and gap rows
	/// (`Configuration/Generated/Water/RPC.rs`). Declared directly so dispatch
	/// consumers reach `Generated::RPC` without a `pub use` re-export.
	#[path = "../../Generated/Water/RPC.rs"]
	pub mod RPC;
}

/// Authored override tree (`Configuration/Override/Water/`): each
/// `<Surface>.rs` replaces the Water-generated file for that surface without
/// touching `Configuration/Generated/Water/` or `Configuration/Source/`.
/// `Module.rs` is the generated-style module index and `Matrix.rs` the
/// override tile table `(tile, candidate, match)`. Gated behind
/// `Water_Override` (which implies `Water_Generated`); with the feature off the
/// tree is not compiled and lookup falls from manual Source straight to
/// Generated.
#[cfg(feature = "Water_Override")]
pub mod Override {
	include!("../Override/Water/Module.rs");

	/// Override tile table (`Configuration/Override/Water/Matrix.rs`).
	pub mod Matrix {
		include!("../Override/Water/Matrix.rs");
	}
}

/// Main entry point for both mobile and desktop builds.
#[allow(unexpected_cfgs)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn main() { Binary::Main::Entry::Fn(); }
