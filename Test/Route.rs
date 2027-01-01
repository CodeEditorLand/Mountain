//! # LibraryMountain::Test::Route: build-organization route record tests
//!
//! ## Contract
//!
//! - `Presets_All_Validate`: every named preset resolves and passes `Validate`.
//! - `Every_Existing_Profile_Maps_To_A_Valid_Preset`: every profile in
//!   `PROFILES` (existing profiles and the proposed route profiles) maps onto a
//!   preset and validates; no configuration is discarded.
//! - `Every_Overlay_Is_Preserved`: every `.env.Land.*` overlay name is in
//!   `OVERLAYS`; route-relevant overlays map onto a preset and tier-only
//!   overlays return `None` without touching the route.
//! - `Defaults_To_Sidecar`: no env keys resolve to the current product route
//!   (`Tauri`/`Static`/`CocoonNode`/`TauriIPC`/`Static,ExtensionHost`).
//! - `From_Pairs_Applies_Field_Overrides`: `LandRoute` + dimension overrides
//!   compose; `LandProfile` maps by profile name.
//! - `Invalid_Combinations_Name_The_Field`: each invalid Route combination is
//!   refused with `Invalid_Route: <Field>=` naming the offending field.
//! - `VinegRPCWeb_Transport_Is_Routable`: `VinegRPCWeb` parses, validates for
//!   `Shell=Tauri` and `Shell=Browser` with
//!   `Static`/`Bundled`/`Sky`/`Embedded`, is refused for
//!   Node/Electron/Server/Desktop/RemoteWeb/None, and reports the gRPC window
//!   path (no R5 channel server).
//! - `Unknown_Env_Values_Name_The_Field`: unknown preset/profile/dimension
//!   values are refused naming the key.
//! - `Branches_Select_The_Route_Actions`: `Server_Branch`, `Embedded_Branch`,
//!   `Spawns_Cocoon`, `Uses_Shims`, `Uses_Localhost` and `Initial_URL` pick the
//!   right boot action per route (Server launches the server + URL, Static
//!   skips Cocoon, Embedded uses the asset protocol, etc.).
//! - `GroveWASM_Extension_Host_Is_Available`: `Extension_Host_Available` is
//!   true for the `Grove` and `GroveWeb` presets (Grove WASM extension host
//!   launched via the `ExtensionHostGrove` feature) and true for Cocoon,
//!   WebWorker, ServerNode and host-less presets.
//! - `Dev_URL_Overrides_The_Localhost_Window`: a non-empty `LandDevURL` wins
//!   over `LocalhostURL` for the static/sky/bundled window (with or without
//!   `folder=...`), while Server still loads its server URL and Embedded still
//!   returns the empty `WebviewURL::App` target.
//! - `Server_Args_And_URL`: the vanilla server flags and URL are exact.
//!
//! ## Limits
//!
//! - Pure: never spawns a process or touches the filesystem.
//! - `From_Env` is exercised through `From_Pairs`; the process env is not
//!   mutated.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Route/Branches.rs"]
pub mod Branches;
#[path = "Route/Presets.rs"]
pub mod Presets;
#[path = "Route/Transport.rs"]
pub mod Transport;
#[path = "Route/Support.rs"]
mod Support;
