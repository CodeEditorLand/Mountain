//! # UserdataDir::Base: the canonical userdata path
//!
//! ## What this is
//!
//! The resolved Tauri `app_data_dir`, cached so the first caller pays for the
//! lookup and every later one reads it.
//!
//! ## What it refuses
//!
//! - A second resolution: `OnceLock` is set once, so two callers cannot
//!   disagree about where the userdata directory is.

use std::sync::OnceLock;

pub(crate) static Const:OnceLock<String> = OnceLock::new();
