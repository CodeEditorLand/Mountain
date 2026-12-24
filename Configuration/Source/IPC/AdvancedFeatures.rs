//! # LibraryMountain::IPC::AdvancedFeatures: performance and collaboration
//!
//! ## Contract
//!
//! - `MUST` keep the `Features` aggregator, its DTOs (`CachedMessage`,
//!   `CollaborationPermissions`, `CollaborationSession`, `MessageCache`,
//!   `PerformanceStats`) and the bootstrap (`InitializeAdvancedFeatures`) under
//!   the `Model` category, and the four `mountain_*` Tauri commands (`Create`,
//!   `Cache`, `Sessions`, `Performance`) under the `Commands` category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their behaviour.
//!
//! ## Categories
//!
//! - `Model` groups the advanced-feature DTOs, aggregator and bootstrap:
//!   `CachedMessage`, `CollaborationPermissions`, `CollaborationSession`,
//!   `Features`, `InitializeAdvancedFeatures`, `MessageCache` and
//!   `PerformanceStats`.
//! - `Commands` groups the four `mountain_*` Tauri commands: `Create`, `Cache`,
//!   `Sessions` and `Performance`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`AdvancedFeatures::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Model;

pub mod Commands;

pub use Model::*;

pub use Commands::*;
