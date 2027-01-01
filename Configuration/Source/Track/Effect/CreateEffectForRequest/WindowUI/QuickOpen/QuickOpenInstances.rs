//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::QuickOpen::QuickOpenInstances: per-instance quick-open state
//!
//! ## Contract
//!
//! - `Static`: keeps per-instance quick-open state keyed by the instance id
//!   Cocoon allocates.
//!
//! ## Limits
//!
//! - In-memory map; entries are removed by `MainThreadQuickOpenShape.dispose`
//!   and live for the process otherwise.

/// Per-instance QuickOpen state keyed by the instance id Cocoon allocates.
pub static Static: Lazy<Mutex<bbtree::unsync::BBTreeMap<u64, Value>>> =
	Lazy::new(|| Mutex::new(bbtree::unsync::BBTreeMap::new()));

use std::sync::Mutex;

use once_cell::sync::Lazy;
use serde_json::Value;
