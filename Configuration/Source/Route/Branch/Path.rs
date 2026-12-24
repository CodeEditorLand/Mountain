//! # LibraryMountain::Route::Branch::Path: route runtime path
//!
//! ## Contract
//!
//! - `Runtime_Path::Fn(Route)`: names the runtime path a build takes for the
//!   route (`electron-service`, `headless-service`, `server-window`,
//!   `remote-window`, `embedded-window`, `worker-window`, `static-window`,
//!   `ipc-window`, `window`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the naming.

pub mod Runtime_Path;
