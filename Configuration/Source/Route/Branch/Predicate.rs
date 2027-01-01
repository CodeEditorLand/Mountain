//! # LibraryMountain::Route::Branch::Predicate: route branch predicates
//!
//! ## Contract
//!
//! - `Server_Branch::Fn`, `Embedded_Branch::Fn`, `Spawns_Cocoon::Fn`,
//!   `Spawns_Grove::Fn`, `Extension_Host_Available::Fn`,
//!   `Uses_gRPC_Renderer::Fn`, `Uses_Vine_Server::Fn`, `Uses_Shims::Fn`,
//!   `Uses_Localhost::Fn`, `Opens_Window::Fn` and `Uses_Channel_Server::Fn`:
//!   pure predicates over `Route::Record::RouteRecordRow`. They are the runtime
//!   adapters for the unified `FeatureCore` capabilities.
//!   `Extension_Host_Available` is true for all extension hosts including
//!   `GroveWASM`, which now launches the Grove WASM extension host via the
//!   `ExtensionHostGrove` feature. `Spawns_Grove` is true for `GroveWASM`
//!   routes.
//! - `MUST` read the resolved record only; no env or process access.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each predicate.

pub mod Embedded_Branch;

pub mod Extension_Host_Available;

pub mod Opens_Window;

pub mod Server_Branch;

pub mod Spawns_Cocoon;

pub mod Spawns_Grove;

pub mod Uses_Channel_Server;

pub mod Uses_gRPC_Renderer;

pub mod Uses_Localhost;

pub mod Uses_Shims;

pub mod Uses_Vine_Server;
