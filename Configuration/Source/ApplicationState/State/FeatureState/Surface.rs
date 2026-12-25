//! # LibraryMountain::ApplicationState::State::FeatureState::Surface: surface feature state
//!
//! ## Contract
//!
//! - Declares `OutputChannels`, `Terminals`, `TreeViews` and `Webviews`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each feature
//!   slice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OutputChannels;

pub mod Terminals;

pub mod TreeViews;

pub mod Webviews;
