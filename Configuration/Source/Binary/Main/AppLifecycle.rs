//! # LibraryMountain::Binary::Main::AppLifecycle: Tauri setup hook orchestration
//!
//! ## Contract
//!
//! - `Setup::Fn(<App>, <AppHandle>, <LocalhostURL>, <Scheduler>, <State>) ->
//!   Result<(), Box<dyn Error>>`: runs the setup sequence: localhost URL
//!   registration, tray, command registration, IPC server, main window, menu,
//!   debug DevTools/DebugServer, CloseRequested intercept and Destroyed
//!   extension-lock cleanup, readiness-gated deep-link delivery, userdata
//!   directories, memento hydration, environment/runtime creation, status
//!   reporter, advanced features, Wind sync and async post-setup services.
//! - `MUST` propagate window-build failure: `WindowBuild` errors return `Err`.
//! - Schema index: declares the lifecycle step leaves `Close`, `Dirs`, `Gate`,
//!   `Memento`, `PostSetup`, `Prelude`, `Registrations`, `Services`, `Window`
//!   and `Setup`; `Setup::Fn` delegates to them in order.
//!
//! ## Limits
//!
//! - Non-critical registration failures (tray, commands, IPC server, status
//!   reporter, advanced features, Wind sync) are logged only.
//! - Post-setup services run in a detached async task; `Setup::Fn` returns
//!   before they finish.
//!
//! ## Categories
//!
//! - `Lifecycle` groups the setup steps: `Setup`, `Close`, `Dirs`, `Prelude`,
//!   `Registrations`, `Services`, `PostSetup` and `Window`.
//! - `Support` groups the disable gate and memento support leaves: `Gate`,
//!   `Memento` and `MementoFlush`.
//! - `TraceStep` stays declared at this root with its original `#[macro_use]`
//!   so the lifecycle checkpoint macro keeps its textual scope.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`AppLifecycle::<Child>`) remains valid.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Logs a lifecycle checkpoint through `dev_log!`.
#[macro_use]
pub mod TraceStep;

pub mod Lifecycle;

pub mod Support;

pub use Lifecycle::*;

pub use Support::*;
