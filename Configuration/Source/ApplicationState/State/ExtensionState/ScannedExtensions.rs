//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions: scanned extension metadata
//!
//! ## Contract
//!
//! - `Struct`: holds scanned extension metadata keyed by
//!   identifier.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`: read,
//!   mutate and query the scanned extension map.
//! - `SetAll(<extensions>) -> ()`: replaces every entry with `<extensions>`.
//!
//! ## Limits
//!
//! - A missing identifier yields `None`; removing an absent identifier is a
//!   no-op.
//! - `SetAll` and `Clear` remove keys one at a time through the shared map.

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;

/// Scanned extensions containing discovered extension metadata.
#[derive(Clone)]
pub struct Struct {
	/// Scanned extensions by identifier.
	pub ScannedExtensions:Arc<BBTreeMap<String, ExtensionDescriptionStateDTO>>,
}

pub mod ImplDefault;
pub mod GetAll;
pub mod Get;
pub mod SetAll;
pub mod AddOrUpdate;
pub mod Remove;
pub mod Clear;
pub mod Count;
pub mod Contains;
