//! # Mountain::Track::Webview: webview guest message forwarding
//!
//! ## What this is
//!
//! Webview-guest message forwarding; callers spell
//! `Track::Webview::MountainWebviewPostMessageFromGuest::MountainWebviewPostMessageFromGuest`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns
//!   forwarding.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview guest post-message handler.
pub mod MountainWebviewPostMessageFromGuest;
