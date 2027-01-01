//! # LibraryMountain::ExtensionManagement::Enablement::Query::Parse: Parse

/// Parse a wire value (JSON string or array of `{id}` / strings) into ids.
pub fn Fn(Value:&Value) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	Collect::Fn(Value, &mut Out);

	Out.sort();

	Out.dedup();

	Out
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use serde_json::{Value, json};

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ExtensionManagement::Enablement::Query::Collect,
	dev_log,
};
