//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::State::DerivedKey: derived key cache
//!

use std::sync::OnceLock;

/// Process-wide cache of the derived key, including a failed lookup.
pub(in crate::IPC::WindServiceHandlers::Shared::Encryption::Key) static Static:OnceLock<Option<[u8; 32]>> = OnceLock::new();
