//! # LibraryMountain::Route::Branch: route branches, features and runtime path
//!
//! ## Contract
//!
//! - `Predicate`: pure predicates over the resolved route (`Server_Branch`,
//!   `Embedded_Branch`, `Spawns_Cocoon`, `Extension_Host_Available`,
//!   `Uses_gRPC_Renderer`, `Uses_Shims`, `Uses_Localhost`, `Opens_Window`,
//!   `Uses_Channel_Server`). `Extension_Host_Available` is false for
//!   `GroveWASM`, which has no runnable Grove host launch path.
//! - `Feature::Required_Features::Fn`: Cargo features a build must enable to
//!   serve the route's branches.
//! - `Path::Runtime_Path::Fn`: the runtime path a build takes for the route.
//! - `MUST` read the resolved `Route::Record::Struct`; no env or process
//!   access.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each branch
//!   query.

pub mod Feature;

pub mod Path;

pub mod Predicate;
