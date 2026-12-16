//! # Utilities::UserdataDir: the userdata base directory
//!
//! ## What this is
//!
//! The canonical userdata base directory (Tauri `app_data_dir`) and the
//! first-access scaffolding around it. The state lives here; `Get`, `Set` and
//! `Ensure` are the operations over it.
//!
//! ## What it refuses
//!
//! - A re-resolved path per call: the base is cached once.
//! - A second scaffold: the initialised flag is checked before anything is
//!   created.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Base;

pub mod Ensure;

pub mod Get;

pub mod Initialized;

pub mod Set;
