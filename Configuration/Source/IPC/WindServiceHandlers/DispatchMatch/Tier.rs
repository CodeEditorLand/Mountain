//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Tier: routing tier resolution
//!
//! ## Contract
//!
//! - `Routing` resolves each capability's routing tier through the generated
//!   FeatureCore capability query
//!   (`Generated_FeatureCore::Runtime::Capability::Resolve`): the runtime
//!   `Tier<Name>` environment override, then the selected profile's resolved
//!   capability value, then the registry default.
//! - No hand-authored baseline table or fallback literal exists here: the one
//!   capability decision lives in `FeatureCore::Registry::CAPABILITIES` and is
//!   projected into the generated FeatureCore manifest.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Routing;
