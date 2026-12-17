//! # Mountain::ApplicationState::State::FeatureState::OutputChannels
//!
//! ## What this is
//!
//! Output channel state tracking channels keyed by channel ID with metadata and
//! buffered output; it declares `OutputChannelState` and holds no definition of
//! its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns buffers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Output channel state container.
pub mod OutputChannelState;
