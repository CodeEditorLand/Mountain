//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Channels: policy and signing channels
//!
//! Router for the policy and signing channels; each child owns one handler.

/// Policy channel (`policy`).
#[path = "Policy.rs"]
pub mod Policy;

/// HMAC-SHA256 signing channel (`sign`).
#[path = "Sign.rs"]
pub mod Sign;
