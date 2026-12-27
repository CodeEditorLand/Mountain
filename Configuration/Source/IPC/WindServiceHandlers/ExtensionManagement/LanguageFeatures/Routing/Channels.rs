//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Routing::Channels: channels this bridge owns
//!
//! ## Contract
//!
//! - `Const`: the `"language:*"` channels routed by `Routing::Route`'s match
//!   arms. The rows are derived from that Rust source by `Maintain FactKeys`;
//!   the table lives in `Configuration/Generated/Fact/Keys.rs` as
//!   `Generated_Fact_Keys::LanguageFeatureChannels::Const`.
//! - `MUST NOT` be edited by hand: add or remove a `Route` arm and run
//!   `Maintain FactKeys`.
//!
//! ## Limits
//!
//! - Only as current as the last `Maintain FactKeys` run;
//!   `Keys.certificate.json` records the input and output digests.

/// Channels this bridge owns.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) use crate::Generated_Fact_Keys::LanguageFeatureChannels::Const;
