//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Lifecycle: lifecycle UI handlers
//!
//! ## Contract
//!
//! - `MUST` declare the lifecycle UI handlers: `LifecycleGetPhase`,
//!   `LifecycleRequestShutdown` and `LifecycleWhenPhase`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Lifecycle/LifecycleGetPhase.rs"]
pub mod LifecycleGetPhase;

#[path = "Lifecycle/LifecycleRequestShutdown.rs"]
pub mod LifecycleRequestShutdown;

#[path = "Lifecycle/LifecycleWhenPhase.rs"]
pub mod LifecycleWhenPhase;
