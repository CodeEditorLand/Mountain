//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations: the decoration data per document
//!
//! ## Contract
//!
//! - `DecorationsState`: stores one JSON decoration value per document URI and
//!   tracks registered decoration type keys.
//! - `GetDecoration(<URI>) -> Option<Value>`: returns the stored value or
//!   `None` when the URI has no decoration.
//! - `SetDecoration`/`ClearDecoration`/`GetAll`: store, remove or snapshot the
//!   per-URI decorations.
//! - `RegisterTypeKey(<Key>) -> bool`: returns `true` only when the key was not
//!   already known.
//!
//! ## Limits
//!
//! - Does not validate the decoration JSON shape.
//! - Does not remove a known type key.

pub mod DecorationData;
pub mod DecorationsState;

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Value;
use crate::dev_log;
