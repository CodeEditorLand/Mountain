//! # Mountain::Workspace: workspace lifecycle
//!
//! ## What this is
//!
//! `.code-workspace` parsing, multi-root folder resolution and
//! workspace-scoped configuration.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the workspace children
//!   own parsing and validation.
