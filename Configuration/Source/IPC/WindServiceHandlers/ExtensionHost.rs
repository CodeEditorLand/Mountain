//! # Mountain::IPC::WindServiceHandlers::ExtensionHost: lifecycle handlers
//!
//! ## What this is
//!
//! VS Code extension-host lifecycle handlers: the `extensionHostStarter:*`
//! channel (`StarterCreate`, `StarterStart`, `StarterKill`,
//! `StarterGetExitInfo`, `StarterWaitForExit`) and the
//! `extensionhostdebugservice:*` channel (`DebugServiceReload`,
//! `DebugServiceClose`), plus `ExtensionHostRouter`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   lifecycle.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DebugServiceClose;

pub mod DebugServiceReload;

pub mod ExtensionHostRouter;

pub mod StarterCreate;

pub mod StarterGetExitInfo;

pub mod StarterKill;

pub mod StarterStart;

pub mod StarterWaitForExit;
