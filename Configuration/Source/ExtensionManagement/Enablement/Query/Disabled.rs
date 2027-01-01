//! # LibraryMountain::ExtensionManagement::Enablement::Query::Disabled: Disabled

/// The identifiers currently disabled, lowercased and sorted.
pub fn Fn(Environment:&MountainEnvironment) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Value in [
		Environment.ApplicationState.Configuration.GetGlobalMementoValue(
			crate::Constants::DisabledExtensionsStoragePath,
		),

		Environment.ApplicationState.Configuration.GetWorkSpaceMementoValue(
			crate::Constants::DisabledExtensionsStoragePath,
		),
	] {
		match Value {
			Some(Each) => Collect::Fn(&Each, &mut Out),

			None => {},
		}
	}

	// A workspace (or the global scope) can re-enable an extension that is
	// disabled (`extensionsIdentifiers/enabled`). The effective disabled set
	// Cocoon must honour subtracts those overrides.
	let mut Enabled:Vec<String> = Vec::new();

	for Value in [
		Environment.ApplicationState.Configuration.GetGlobalMementoValue(
			crate::Constants::EnabledExtensionsStoragePath,
		),

		Environment.ApplicationState.Configuration.GetWorkSpaceMementoValue(
			crate::Constants::EnabledExtensionsStoragePath,
		),
	] {
		match Value {
			Some(Each) => Collect::Fn(&Each, &mut Enabled),

			None => {},
		}
	}

	if !Enabled.is_empty() {
		Out.retain(|ID| !Enabled.iter().any(|Each| Each == ID));
	}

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
