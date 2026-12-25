//! # LibraryMountain::Route::Branch::Predicate: route branch predicates
//!
//! ## Contract
//!
//! - `Server_Branch::Fn`, `Embedded_Branch::Fn`, `Spawns_Cocoon::Fn`,
//!   `Uses_Grpc_Renderer::Fn`, `Uses_Shims::Fn`, `Uses_Localhost::Fn`,
//!   `Opens_Window::Fn` and `Uses_Channel_Server::Fn`: pure predicates over
//!   `Route::Record::Struct`.
//! - `MUST` read the resolved record only; no env or process access.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each predicate.

pub mod Embedded_Branch;

pub mod Opens_Window;

pub mod Server_Branch;

pub mod Spawns_Cocoon;

pub mod Uses_Channel_Server;

pub mod Uses_Grpc_Renderer;

pub mod Uses_Localhost;

pub mod Uses_Shims;
