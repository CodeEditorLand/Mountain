//! # LibraryMountain::IPC::AdvancedFeatures::Model: advanced-feature model and aggregator
//!
//! Router for the advanced-feature DTOs, aggregator and bootstrap; each child
//! owns one item.

#[path = "CachedMessage.rs"]
pub mod CachedMessage;

#[path = "CollaborationPermissions.rs"]
pub mod CollaborationPermissions;

#[path = "CollaborationSession.rs"]
pub mod CollaborationSession;

#[path = "Features.rs"]
pub mod Features;

#[path = "InitializeAdvancedFeatures.rs"]
pub mod InitializeAdvancedFeatures;

#[path = "MessageCache.rs"]
pub mod MessageCache;

#[path = "PerformanceStats.rs"]
pub mod PerformanceStats;
