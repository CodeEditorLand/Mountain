//! # Mountain::IPC::WindServiceHandlers::Utilities::LocalhostURL
//!
//! ## What this is
//!
//! Holds the localhost plugin base URL (`http://localhost:<port>`) in a
//! `OnceLock`; `Get` and `Set` expose atomic accessors.
//!
//! ## What it refuses
//!
//! - A second write: the `OnceLock` ignores it.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub(crate) static URL:std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub mod Get;

pub mod Set;
