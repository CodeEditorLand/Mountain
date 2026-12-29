//! # LibraryMountain::Library: native backend for Land
//!
//! ## Contract
//!
//! - Crate root: declares `Script`, `Template`, `CLI`, `Assembly`,
//!   `Diagnostics`, `IPC`, `Track`, `ApplicationState`, `Environment`,
//!   `RunTime`, `Vine`, `RPC`, `Transport`, `Wiring`, `AtlasNodes`,
//!   `ProcessManagement`, `FileSystem`, `ExtensionManagement`, `Command`,
//!   `Editor`, `Workspace`, `LandFixTier`, `Binary`, `Shim`, `Surface`, `Path`,
//!   `Tile`, `TileSet`, `Route`, `Boundary`, `Relay`, `VSCode`, `Tables`,
//!   `Generated`, `Generated_Transport`, `Generated_Fact_Keys`,
//!   `Generated_ConfigurationModel`, `Generated_DTO`, `Override`, `VSCodeAPI`
//!   and `ExtHostRPC`; owns `main`.
//! - `Script` (`Script!`): includes one compiled script from
//!   `OUT_DIR/<Path>.js` (the build's esbuild output).
//! - `Tables` (`Tables::AgentDirectories`, `Tables::Constants`,
//!   `Tables::TauriConfig`, `Tables::Lifecycle`, `Tables::EffectClaims`,
//!   `Tables::Walk`, `Tables::Find`): Rest-fact tables compiled into the binary
//!   from `Configuration/Generated/Rest/`.
//! - `Generated` (`Water_Generated`): the Water-generated tile tree
//!   (`Configuration/Generated/Water/`), declared over the generated files.
//! - `Generated_Transport`: generated transport manifest rows over
//!   `Configuration/Generated/Transport/Manifest.rs`.
//! - `Generated_Fact_Keys`: key tables derived from parsed VS Code facts over
//!   `Configuration/Generated/Fact/Keys.rs` (`LanguageFeatureChannels::Const`),
//!   written by `Maintain FactKeys`; the bridge modules re-export the constants
//!   instead of holding literals.
//! - `Generated_ConfigurationModel`: the one typed configuration model
//!   (`Land.ConfigurationModel/1`: `PROPERTIES`, `DEFAULTS`, `DIGEST`) over
//!   Rest's generated `Configuration/Generated/ConfigurationModel.rs`, written
//!   by `Rest Inspect Fact`; Mountain's configuration provider projects its
//!   default tree from these tables instead of re-walking extension manifests.
//! - `Generated_DTO`: generated DTO aliases over
//!   `Configuration/Generated/DTO/`.
//! - `Override` (`Water_Override`): the authored override tree over
//!   `Configuration/Override/Water/`.
//! - `VSCodeAPI` and `ExtHostRPC` are derived at compile time by
//!   `Grammar::ModuleTree!` from their Source files, checked against the Water
//!   `Surfaces.rs`/`RPC.rs` surface rows; no hand-authored module list.
//! - `main()`: calls `Binary::Main::Entry::Boot::Fn` and starts the
//!   application.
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
#[macro_use]
#[path = "Library/Script.rs"]
pub mod Script;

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

/// Runtime feature availability over the generated `FeatureCore` manifest:
/// typed availability state, profile selection, bounded fallback ledger, OTel
/// fallback/degradation counters and spans, startup summary and DebugREPL
/// `availability` form support.
pub mod FeatureAvailability;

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

/// The generated resource destinations: host placements, the Cocoon entry and
/// the fixed frontend roots, rendered from the one typed resource table.
pub mod ResourcePath;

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
/// (`lifecyclePhase`) and `EffectClaims` (`effectClaims`), plus the generic
/// `Walk`/`Find` wrappers. Grouped here so the crate root's module list stays
/// the layer order.
#[path = "Library/Tables.rs"]
pub mod Tables;

/// Water-generated tile tree (`Configuration/Generated/Water/`, written by
/// `Water Emit --Mountain <MountainRoot> --WaterDir <water-dir>`): one module
/// per mapped surface with `TILE`/`SURFACE`/`MATCH` consts, plus `Matrix::TILE`
/// (the active `(tile, candidate, match)` table). Gated behind
/// `Water_Generated`: Water owns the tree, and the default build compiles
/// without it.
#[cfg(feature = "Water_Generated")]
#[path = "Library/Generated.rs"]
pub mod Generated;

/// Generated transport manifest rows
/// (`Configuration/Generated/Transport/Manifest.rs`): `Entries()`,
/// `Channels()`, the packed `ENTRY_COLUMNS`/`CHANNEL_COLUMNS` tables and
/// `Catalog()`. Wired at the crate root so the generated tables are compiled
/// and reachable as
/// `LibraryMountain::Generated_Transport::*`.
#[path = "../Generated/Transport/Manifest.rs"]
pub mod Generated_Transport;

/// Generated dispatch graph rows
/// (`Configuration/Generated/Transport/DispatchGraph.rs`): one typed row per
/// transport manifest entry plus the `Swallow/<pattern>` provider-policy rows
/// the Track/Effect `Shim` domain and `Shim::SwallowMap` read instead of a
/// second rule table.
#[path = "../Generated/Transport/DispatchGraph.rs"]
pub mod Generated_Transport_DispatchGraph;

/// Generated unified feature-core manifest
/// (`Configuration/Generated/FeatureCore/Manifest.rs`, written by
/// `Maintain FeatureCore`): the compact per-profile `ProfileSnapshot` rows
/// (`PROFILES`, feature indices resolved through the generated
/// `Features(Profile)` resolver), the feature and capability registries
/// (`FEATURES`, `CAPABILITIES`) and the generated `Compiled` Cargo-gate map.
/// Wired at the
/// crate root so the runtime availability consumer reads
/// `LibraryMountain::Generated_FeatureCore::*`; no second capability table
/// exists in Mountain.
#[path = "../Generated/FeatureCore/Manifest.rs"]
pub mod Generated_FeatureCore;

/// Generated fact-derived key tables (`Configuration/Generated/Fact/Keys.rs`,
/// written by `Maintain FactKeys`): the SCM protocol methods and the
/// language-feature bridge's owned channels. Wired at the crate root so the
/// tables are compiled and reachable as
/// `LibraryMountain::Generated_Fact_Keys::*`; `Keys.certificate.json` records
/// the input and output digests.
#[path = "../Generated/Fact/Keys.rs"]
pub mod Generated_Fact_Keys;

/// Generated typed projection of the declared `vscode.d.ts` API signature rows
/// (`Configuration/Generated/Fact/VSCodeAPI.rs`, written by `Rest Inspect
/// Fact` from `Store::Upstream::VSCodeAPI` rows). Wired at the crate root so
/// `IPC::ReactorSchema` and the provider catalog read the typed rows at compile
/// time; no JSON document is embedded.
#[path = "../Generated/Fact/VSCodeAPI.rs"]
pub mod Generated_Fact_VSCodeAPI;

/// Generated typed projection of the `vscode.d.ts` inventory and exported
/// namespace surface pairs (`Configuration/Generated/Fact/VSCodeDts.rs`,
/// written by `Rest Inspect Fact` from `Store::Upstream::VSCodeDTS` and
/// `Store::Upstream::VSCodeDTSSurface` rows). Wired at the crate root so
/// `IPC::ReactorSchema` and the provider catalog read the typed rows at compile
/// time.
#[path = "../Generated/Fact/VSCodeDts.rs"]
pub mod Generated_Fact_VSCodeDts;

/// Generated fact-derived language-association tables
/// (`Configuration/Generated/Fact/LanguageAssociations.rs`, written by
/// `Maintain LanguageAssociations`): built-in extension, filename and
/// filename-pattern associations, lowercased aliases and the language-id
/// baseline. Wired at the crate root so the tables are compiled and reachable
/// as `LibraryMountain::Generated_Fact_LanguageAssociations::*`.
#[path = "../Generated/Fact/LanguageAssociations.rs"]
pub mod Generated_Fact_LanguageAssociations;

/// Generated asset tables (`Configuration/Generated/Asset/Tables.rs`, written
/// by `Maintain AssetTables`): typed extension-to-media-type rows projected
/// from `Hosted::MIME::FromExtension::ROWS` with the `Cacheable` and
/// `AssetRequest` policy flags consumed by the scheme handlers. Wired at the
/// crate root so the tables are compiled and reachable as
/// `LibraryMountain::Generated_Asset_Tables::*`.
#[path = "../Generated/Asset/Tables.rs"]
pub mod Generated_Asset_Tables;

/// Generated configuration model
/// (`Element/Rest/Configuration/Generated/ConfigurationModel.rs`, written by
/// `Rest Inspect Fact`): one typed `Land.ConfigurationModel/1` projection with
/// `PROPERTIES` (keys, types, canonical JSON defaults, scopes, descriptions,
/// enums and declaring extension) and `DEFAULTS` (language-scoped
/// `configurationDefaults` rows). Wired at the crate root so Mountain's
/// configuration provider reads the single generated owner instead of walking
/// scanned extension manifests at runtime.
#[path = "../../../Rest/Configuration/Generated/ConfigurationModel.rs"]
pub mod Generated_ConfigurationModel;

/// Generated typed command-wire module
/// (`Configuration/Generated/IPC/CommandWire.rs`, written by
/// `Maintain CommandWire`): the serde wire enums `FileCommand` and
/// `DomainCommand`, their `(variant, channel, wire)` row tables and the
/// `wire()` dispatch for both decoded `Command::Enum` types, derived from the
/// descriptor rows and the Common channel table. Wired at the crate root so
/// the module is compiled and reachable as
/// `LibraryMountain::Generated_CommandWire::*`; `CommandWire.certificate.json`
/// records the input and output digests.
#[path = "../Generated/IPC/CommandWire.rs"]
pub mod Generated_CommandWire;

/// Generated DTO aliases (`Configuration/Generated/DTO/`, written by
/// `Maintain Codegen DTO`): one module per Common DTO family, each holding
/// `pub type` aliases from the Mountain wire types to their Common targets.
#[path = "Library/Generated_DTO.rs"]
pub mod Generated_DTO;

/// Authored override tree (`Configuration/Override/Water/`): each
/// `<Surface>.rs` replaces the Water-generated file for that surface without
/// touching `Configuration/Generated/Water/` or `Configuration/Source/`.
/// `Module.rs` is the generated-style module index and `Matrix.rs` the
/// override tile table `(tile, candidate, match)`. Gated behind
/// `Water_Override` (which implies `Water_Generated`); with the feature off the
/// tree is not compiled and lookup falls from manual Source straight to
/// Generated.
#[cfg(feature = "Water_Override")]
#[path = "Library/Override.rs"]
pub mod Override;

/// Main entry point for both mobile and desktop builds.
#[allow(unexpected_cfgs)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn main() { Binary::Main::Entry::Boot::Fn(); }

/// Rest-fact table aliases re-exported at the crate root for existing
/// consumers (`crate::AgentDirectories`, `crate::Constants`,
/// `crate::EffectClaims`, `crate::Lifecycle`,
/// `crate::MainThreadOwnership`, `crate::TauriConfig`).
pub use Tables::{
	AgentDirectories,
	Constants,
	EffectClaims,
	Lifecycle,
	MainThreadOwnership,
	TauriConfig,
};
