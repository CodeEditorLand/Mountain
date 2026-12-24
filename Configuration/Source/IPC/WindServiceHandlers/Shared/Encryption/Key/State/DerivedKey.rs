//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::State::DerivedKey: derived key cache
//!

/// Process-wide cache of the derived key, including a failed lookup.
pub(in crate::IPC::WindServiceHandlers::Shared::Encryption::Key) static Static:OnceLock<Option<[u8; 32]>> = OnceLock::new();

use std::sync::OnceLock;
