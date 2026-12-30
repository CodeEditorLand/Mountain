//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Tier: routing tier resolution
//!
//! ## Contract
//!
//! - `Routing` resolves each capability's routing tier from the runtime
//!   environment, then the baked build-profile snapshot
//!   (`LandFixTier::Baked`), then the generated FeatureCore capability default
//!   (`Generated_FeatureCore::Runtime::Capability::Default`).
//! - No hand-authored baseline table or fallback literal exists here: the one
//!   capability decision lives in `FeatureCore::Registry::CAPABILITIES` and is
//!   projected into the generated FeatureCore manifest.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Routing;
