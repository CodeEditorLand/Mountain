//! # LibraryMountain::IPC::AdvancedFeatures: performance and collaboration
//!
//! ## Contract
//!
//! - Declares the advanced-feature surface: the `Features` aggregator, its DTOs
//!   (`CachedMessage`, `CollaborationPermissions`, `CollaborationSession`,
//!   `MessageCache`, `PerformanceStats`), the bootstrap
//!   (`InitializeAdvancedFeatures`) and the four `mountain_*` Tauri commands
//!   (`Create`, `Cache`, `Sessions`, `Performance`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CachedMessage;

pub mod CollaborationPermissions;

pub mod CollaborationSession;

pub mod Features;

pub mod InitializeAdvancedFeatures;

pub mod MessageCache;

pub mod PerformanceStats;

pub mod Create;

pub mod Cache;

pub mod Sessions;

pub mod Performance;
