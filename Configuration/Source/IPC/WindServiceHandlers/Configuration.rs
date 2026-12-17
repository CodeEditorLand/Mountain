//! # Mountain::IPC::WindServiceHandlers::Configuration: config handlers
//!
//! ## What this is
//!
//! Configuration, environment and workbench-configuration handlers; it
//! declares `EnvironmentGet`, `Get`, `Router`, `Update` and `Workbench` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Router` owns dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod EnvironmentGet;

pub mod Get;

pub mod Router;

pub mod Update;

pub mod Workbench;
