//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Workspace: workspace domains
//!
//! ## Contract
//!
//! - Declares `Configuration`, `Commands`, `TreeView`, `Workspace`, `SCM` and
//!   `Task`, each read from its thin `<Root>/<Name>.rs` router.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration effect constructors.
#[path = "../Configuration.rs"]
pub mod Configuration;

/// Commands effect constructors.
#[path = "../Commands.rs"]
pub mod Commands;

/// Tree view effect constructors.
#[path = "../TreeView.rs"]
pub mod TreeView;

/// Workspace effect constructors.
#[path = "../Workspace.rs"]
pub mod Workspace;

/// Source control management effect constructors.
#[path = "../SCM.rs"]
pub mod SCM;

/// Task effect constructors.
#[path = "../Task.rs"]
pub mod Task;
