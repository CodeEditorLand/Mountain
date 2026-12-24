//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetColorScheme::DarkModeCache: cached dark-mode answer
//!

use std::sync::OnceLock;

/// Cached dark-mode answer for the process lifetime; initialised on first use.
///
/// Detection spawns `defaults`, `reg`, `gsettings` or `xfconf-query`, so the
/// answer is computed once and later calls read the cache.
pub(super) static Const:OnceLock<bool> = OnceLock::new();
