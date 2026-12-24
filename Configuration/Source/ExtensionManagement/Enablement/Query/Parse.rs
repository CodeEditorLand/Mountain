//! # LibraryMountain::ExtensionManagement::Enablement::Query::Parse: Parse

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Query::Collect;

/// Parse a wire value (JSON string or array of `{id}` / strings) into ids.
pub fn Fn(Value:&Value) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	Collect::Fn(Value, &mut Out);

	Out.sort();

	Out.dedup();

	Out
}
