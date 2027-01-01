//! # LibraryMountain::ExtensionManagement::Enablement::Persist::SetScoped: SetScoped

/// Shared writer for the disabled/enabled lists under one storage key.
pub(in crate::ExtensionManagement::Enablement) async fn Fn(
	Environment: &MountainEnvironment,

	Key: &str,

	IDs: &[String],

	Workspace: bool,
) {
	let mut Normalized: Vec<String> =
		IDs.iter().map(|ID| ID.to_lowercase()).collect();

	Normalized.sort();

	Normalized.dedup();

	let Serialized = json!(
		Normalized.iter().map(|ID| json!({ "id": ID })).collect::<Vec<_>>()
	);

	let Text =
		serde_json::to_string(&Serialized).unwrap_or_else(|_| "[]".to_string());

	match Workspace {
		true => {
			#[cfg(not(feature = "ReactorMementos"))]
			Environment
				.ApplicationState
				.Configuration
				.SetWorkSpaceMementoValue(
					Key.to_string(),
					Value::String(Text.clone()),
				);

			#[cfg(feature = "ReactorMementos")]
			Environment
				.ApplicationState
				.Configuration
				.SetWorkSpaceMementoValue(
					Key.to_string(),
					Value::String(Text.clone()),
				)
				.await;
		},

		false => {
			#[cfg(not(feature = "ReactorMementos"))]
			Environment.ApplicationState.Configuration.SetGlobalMementoValue(
				Key.to_string(),
				Value::String(Text.clone()),
			);

			#[cfg(feature = "ReactorMementos")]
			Environment
				.ApplicationState
				.Configuration
				.SetGlobalMementoValue(
					Key.to_string(),
					Value::String(Text.clone()),
				)
				.await;
		},
	}

	if let Err(Error) = {
		let Eliminated: std::sync::Arc<
			dyn Storage::Provider::StorageProviderTrait,
		> = Environment.Require();

		Eliminated
	}
	.UpdateStorageValue(!Workspace, Key.to_string(), Some(Value::String(Text)))
	.await
	{
		dev_log!(
			"extensions",
			"warn: [Enablement] failed to persist {} (workspace={}): {}",
			Key,
			Workspace,
			Error
		);
	}
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
