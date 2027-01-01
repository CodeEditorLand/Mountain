//! # LibraryMountain::Test::FeatureGates: Cargo feature honesty gate
//!
//! ## Contract
//!
//! - `Declared_Features()`: every feature declared in `Cargo.toml`'s
//!   `[features]` table (excluding `default`).
//! - `Cfg_Features()`: every feature name referenced by `cfg(feature = "...")`
//!   (or `cfg(not(feature = "..."))`) under `Configuration/Source/**/*.rs`.
//! - `Every_Cfg_Feature_Is_Declared`: a `cfg(feature)` naming an undeclared
//!   feature fails the gate.
//! - `Route_Features_Gate_Code`: each of `RouteServer`, `RouteWindow`,
//!   `RouteEmbedded`, `RouteIPC`, `RouteCocoon` is declared, is not in
//!   `default` (the build script emits the ones the resolved route needs) and
//!   is referenced by at least one `cfg` site.
//! - `Unwired_Features_Are_Documented`: declared features that gate no code
//!   must be exactly the documented allowlist below (so a new empty feature
//!   fails the gate until it either gates code or is documented here).
//! - `Composition_Reactor_Feature_Is_Forwarded`: `ReactorBackend` forwards
//!   `MountainComposition/Reactor`, the leaf declares `Reactor =
//!   ["dep:Reactor"]` with the optional `Reactor` dependency and the
//!   `macros`/`rt`/`sync` tokio features its `#[tokio::test]` sessions need,
//!   and `Tauri::Asset_Proactor` stays behind the `Reactor` cfg.
//! - `RendererService_Is_Gated_Mounted_And_Generic`: the generic
//!   `RendererService` proto block declares exactly the five generic RPCs, the
//!   Mountain protocol copy is byte-identical to Vine's, the implementation
//!   reuses the shared `dispatch_renderer_method` / `gRPCRendererTransport`
//!   seam with one per-connection `Connections` / `ActiveOperations` table and
//!   no second match table or channel registry, and `Initialize` mounts it
//!   behind the shared interceptor under the `RouteCocoon` gate.
//! - `gRPCWeb_Cors_And_Renderer_Config_Are_Wired`: `Initialize` accepts HTTP/1.1
//!   and mounts `gRPCWebLayer`; the adapter carries gRPC-Web/CORS/trailer
//!   markers; `WindowBuild` injects `__LAND_GRPC_ENDPOINT__`/`_TOKEN__`/`_SHELL__`;
//!   Sky passes them to `CreategRPCChannelClient`; NativeH2 TLS refuses a
//!   non-loopback `https://` endpoint without `CaPath`.
//! - `Generated_Transport_Manifest_Is_Wired`: `Library.rs` declares
//!   `Generated_Transport` over `Generated/Transport/Manifest.rs` and its
//!   `ENTRY_COLUMNS`/`Entries`/`CHANNEL_COLUMNS`/`Channels` lengths equal the
//!   generated counts and the string pools start with the absent-value slot.
//!
//! ## Limits
//!
//! - Static text scan: comments and doc strings count as references.
//! - Does not parse `cfg(any(...))`/`cfg(all(...))` specially: the inner
//!   `feature = "..."` tokens are still matched.
//! - The allowlist records existing tier/subsystem flags that `Build.rs` /
//!   profiles select; shrinking it is follow-up work.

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

#[path = "FeatureGates/Features.rs"]
pub mod Features;

#[path = "FeatureGates/Renderer.rs"]
pub mod Renderer;

#[path = "FeatureGates/Transport.rs"]
pub mod Transport;

#[path = "FeatureGates/Support.rs"]
mod Support;
