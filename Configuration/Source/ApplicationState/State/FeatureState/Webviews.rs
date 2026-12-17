//! # Mountain::ApplicationState::State::FeatureState::Webviews
//!
//! ## What this is
//!
//! Webview panel state tracking active panels keyed by panel ID with view
//! state and persisted data; it declares `WebviewState` and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `WebviewState` owns
//!   panels.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview panel state container.
pub mod WebviewState;
