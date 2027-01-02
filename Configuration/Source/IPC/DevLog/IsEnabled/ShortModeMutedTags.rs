//! # LibraryMountain::IPC::DevLog::IsEnabled::ShortModeMutedTags: the short-mode mute list lives in `Console::DevLog` so every embedder hides the same firehose tags

/// The short-mode mute list lives in `Console::DevLog` so every embedder
/// hides the same firehose tags.
pub(in crate::IPC::DevLog::Support::IsEnabled) const Const: &[&str] =
	Console::DevLog::Filter::ShortModeMutedTags::Const;

use std::sync::OnceLock;

use Common::Probe::Diagnostics;

use crate::IPC::DevLog::IsEnabled::ShortModeMutedTags::Const as ShortModeMutedTags;
