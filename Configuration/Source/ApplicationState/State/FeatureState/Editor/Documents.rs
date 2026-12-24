//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents: open document state
//!
//! ## Contract
//!
//! - `Struct`: holds `DocumentStateDTO` values keyed by URI.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`/
//!   `GetURIs`: read, mutate and query the open document map.
//!
//! ## Limits
//!
//! - A missing URI yields `None`; removing an absent URI is a no-op.

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;

/// Open documents state containing documents by URI.
#[derive(Clone)]
pub struct Struct {
	/// Open documents organized by URI.
	pub OpenDocuments:Arc<BBTreeMap<String, DocumentStateDTO>>,
}

pub mod ImplDefault;
pub mod GetAll;
pub mod Get;
pub mod AddOrUpdate;
pub mod Remove;
pub mod Clear;
pub mod Count;
pub mod Contains;
pub mod GetURIs;
