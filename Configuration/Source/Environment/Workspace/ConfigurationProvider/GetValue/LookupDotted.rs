//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::GetValue::LookupDotted: fn

/// Looks `Path` up as a dot-separated path in `Node`.
pub(crate) fn Fn<'a>(Node:&'a Value, Path:&str) -> Option<&'a Value> {

	Path.split('.').try_fold(Node, |Current, Key| Current.get(Key))
}

use Common::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common as Error_Common,
};

use serde_json::Value;

use crate::dev_log;
