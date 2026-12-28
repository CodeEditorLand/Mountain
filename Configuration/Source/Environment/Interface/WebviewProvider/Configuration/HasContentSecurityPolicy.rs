//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::HasContentSecurityPolicy: fn
//!
//! Thin adapter over `Hosted::Authorization::ContentSecurityPolicy::Detect`,
//! which owns the case-insensitive `content-security-policy` token scan.

/// Returns whether `HTML` mentions a Content-Security-Policy token.
pub(crate) fn Fn(HTML:&str) -> bool {
	matches!(
		Hosted::Authorization::ContentSecurityPolicy::Detect(HTML),
		Hosted::Authorization::ContentSecurityPolicy::Present
	)
}

use std::{collections::HashMap, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
