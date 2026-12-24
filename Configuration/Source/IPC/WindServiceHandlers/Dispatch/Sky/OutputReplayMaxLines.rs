//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::OutputReplayMaxLines: replay output cap
//!

/// Per-channel cap on replayed output content. Build logs accumulate
/// megabytes; the workbench only needs the recent tail to repaint the
/// Output panel.
pub(super) const Const:usize = 200;
