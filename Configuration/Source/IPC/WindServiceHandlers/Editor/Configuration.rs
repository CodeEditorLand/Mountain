//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration: config handlers
//!
//! ## Contract
//!
//! - `MUST` expose configuration, environment and workbench-configuration
//!   handlers through the five children: `EnvironmentGet`, `Get`, `Router`,
//!   `Update` and `Workbench`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Router` owns dispatch.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Configuration/EnvironmentGet.rs"]
pub mod EnvironmentGet;

#[path = "Configuration/Get.rs"]
pub mod Get;

#[path = "Configuration/Router.rs"]
pub mod Router;

#[path = "Configuration/Update.rs"]
pub mod Update;

#[path = "Configuration/Workbench.rs"]
pub mod Workbench;
