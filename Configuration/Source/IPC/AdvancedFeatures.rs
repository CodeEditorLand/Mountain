//! # Mountain::IPC::AdvancedFeatures: performance and collaboration
//!
//! ## What this is
//!
//! Advanced IPC features: performance counters, message cache, collaboration
//! session tracking and the four `mountain_*` Tauri commands surfacing them;
//! `Features::Struct` is the aggregator, with DTOs and commands as siblings
//! (`CachedMessage`, `CollaborationPermissions`, `CollaborationSession`,
//! `Features`, `InitializeAdvancedFeatures`, `MessageCache`,
//! `PerformanceStats`, `Create`, `Cache`, `Sessions`, `Performance`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   behaviour.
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
