//! # LibraryMountain::Library: native backend for Land
//!
//! ## Contract
//!
//! - Crate root: declares `Template`, `Assembly`, `IPC`, `Track`,
//!   `ApplicationState`, `Environment`, `RunTime`, `Vine`, `RPC`, `Wiring`,
//!   `ProcessManagement`, `FileSystem`, `ExtensionManagement`, `Command`,
//!   `Editor`, `Workspace`, `LandFixTier`, `Binary`, `Shim`, `Surface`, `Path`,
//!   `VSCode`, `VSCodeAPI` and the feature-gated `Generated`/`Override` trees;
//!   also declares `Generated_Transport` over
//!   `Configuration/Generated/Transport/Manifest.rs`; owns `main`.
//! - `VSCodeAPI` and `ExtHostRPC` are derived at compile time by
//!   `Grammar::ModuleTree!` from their Source files, checked against the Water
//!   `Surfaces.rs`/`RPC.rs` surface rows; no hand-authored module list.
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

/// Transport-neutral renderer seam: `RendererTransport`, central method
/// dispatch and the emitter port.
pub mod Transport;

/// Mountain-local `$executeCommand` wiring graph declaration: tile, RPC
/// family/dispatch, generated RPC tables, generated `Surface` contract and the
/// `Water_Generated` feature gate (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Wiring;

/// Atlas manifest for the Mountain wiring graph.
pub mod AtlasNodes;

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

// Manual `VSCodeAPI` tiles: one file per surface under
// `Configuration/Source/VSCodeAPI/<namespace>/<member>.rs`, implementing the
// generated `Surface` contract by borrowing the existing Mountain handler.
// The module tree is derived at compile time by `Grammar::ModuleTree!` from
// the Source files and the Water `Surfaces.rs` table, so adding a tile needs
// no edit here.
Grammar::ModuleTree! {
	Module: VSCodeAPI,

	Directory: "Configuration/Source/VSCodeAPI",

	Family: "VSCodeAPI",

	Surfaces: "Configuration/Generated/Water/Surfaces.rs",
}

// Manual `ExtHostRPC` tiles: one file per shape/method surface under
// `Configuration/Source/ExtHostRPC/<Shape>/<method>.rs`. The module tree is
// derived at compile time by `Grammar::ModuleTree!` from the Source files and
// the Water `Surfaces.rs` table; a `<Shape>/$<method>` tile is covered by its
// `<Shape>` shape row.
Grammar::ModuleTree! {
	Module: ExtHostRPC,

	Directory: "Configuration/Source/ExtHostRPC",

	Family: "ExtHostRPC",

	Surfaces: "Configuration/Generated/Water/Surfaces.rs",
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

/// Generated transport manifest rows
/// (`Configuration/Generated/Transport/Manifest.rs`): `Entries()`,
/// `Channels()`, `CLASSIFIED` and `Catalog()`. Wired at the crate root so the
/// generated tables are compiled and reachable as
/// `LibraryMountain::Generated_Transport::*`.
#[path = "../Generated/Transport/Manifest.rs"]
pub mod Generated_Transport;

/// Generated DTO aliases (`Configuration/Generated/DTO/`, written by
/// `Maintain Codegen DTO`): one module per Common DTO family, each holding
/// `pub type` aliases from the Mountain wire types to their Common targets.
pub mod Generated_DTO {
	#[path = "../../Generated/DTO/Authentication.rs"]
	pub mod Authentication;

	#[path = "../../Generated/DTO/Chat.rs"]
	pub mod Chat;

	#[path = "../../Generated/DTO/Comments.rs"]
	pub mod Comments;

	#[path = "../../Generated/DTO/Configuration.rs"]
	pub mod Configuration;

	#[path = "../../Generated/DTO/Debug.rs"]
	pub mod Debug;

	#[path = "../../Generated/DTO/Decoration.rs"]
	pub mod Decoration;

	#[path = "../../Generated/DTO/Diagnostic.rs"]
	pub mod Diagnostic;

	#[path = "../../Generated/DTO/Document.rs"]
	pub mod Document;

	#[path = "../../Generated/DTO/DTO.rs"]
	pub mod DTO;

	#[path = "../../Generated/DTO/FileSystem.rs"]
	pub mod FileSystem;

	#[path = "../../Generated/DTO/IPC.rs"]
	pub mod IPC;

	#[path = "../../Generated/DTO/LanguageFeature.rs"]
	pub mod LanguageFeature;

	#[path = "../../Generated/DTO/LanguageModel.rs"]
	pub mod LanguageModel;

	#[path = "../../Generated/DTO/Localization.rs"]
	pub mod Localization;

	#[path = "../../Generated/DTO/Notebook.rs"]
	pub mod Notebook;

	#[path = "../../Generated/DTO/Progress.rs"]
	pub mod Progress;

	#[path = "../../Generated/DTO/SourceControlManagement.rs"]
	pub mod SourceControlManagement;

	#[path = "../../Generated/DTO/StatusBar.rs"]
	pub mod StatusBar;

	#[path = "../../Generated/DTO/Storage.rs"]
	pub mod Storage;

	#[path = "../../Generated/DTO/Tasks.rs"]
	pub mod Tasks;

	#[path = "../../Generated/DTO/Testing.rs"]
	pub mod Testing;

	#[path = "../../Generated/DTO/TreeView.rs"]
	pub mod TreeView;

	#[path = "../../Generated/DTO/UserInterface.rs"]
	pub mod UserInterface;

	#[path = "../../Generated/DTO/Webview.rs"]
	pub mod Webview;

	#[path = "../../Generated/DTO/Window.rs"]
	pub mod Window;

	#[path = "../../Generated/DTO/Workspace.rs"]
	pub mod Workspace;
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
