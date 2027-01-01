//! # LibraryMountain::Route::Branch: route branches, features and runtime path
//!
//! ## Contract
//!
//! - `Predicate`: pure predicates over the resolved route (`Server_Branch`,
//!   `Embedded_Branch`, `Spawns_Cocoon`, `Spawns_Grove`,
//!   `Extension_Host_Available`, `Uses_gRPC_Renderer`, `Uses_Shims`,
//!   `Uses_Localhost`, `Opens_Window`, `Uses_Channel_Server`).
//!   `Extension_Host_Available` is true for all `ExtensionHost` values
//!   including `GroveWASM`, which now launches the Grove WASM extension host
//!   via the `ExtensionHostGrove` feature.
//! - `Feature::Required_Features::Fn`: Cargo features a build must enable to
//!   serve the route's branches.
//! - `Path::Runtime_Path::Fn`: the runtime path a build takes for the route.
//! - `MUST` read the resolved `Route::Record::RouteRecordRow`; no env or
//!   process access.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each branch
//!   query.

pub mod Feature;

pub mod Path;

pub mod Predicate;
