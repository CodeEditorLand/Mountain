//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::HasContentSecurityPolicy: fn

use std::{collections::HashMap, sync::Arc};
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Returns whether `HTML` mentions a Content-Security-Policy token.
pub(super) fn Fn(HTML:&str) -> bool {
	HTML.to_ascii_lowercase().contains("content-security-policy")
}
