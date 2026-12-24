//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Output::OutputChannelFiles: output channel backing files
//!
//! ## Contract
//!
//! - `Static`: maps each `output.create` channel id to its backing file URI.
//!
//! ## Limits
//!
//! - In-memory map; entries live for the process and are removed by
//!   `output.dispose`.

use std::{
	collections::HashMap,
	sync::Mutex,
};

use once_cell::sync::Lazy;

/// File URI backing one MainThreadOutputServiceShape channel, keyed by the
/// channel id returned from `output.create`.
pub static Static:Lazy<Mutex<HashMap<String, String>>> =
	Lazy::new(|| Mutex::new(HashMap::new()));
