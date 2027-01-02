//! # LibraryMountain::Environment::Runtime::DebugProvider::StartDebugging::ResolveNamedConfiguration: resolves a configuration given by name against cached provider configurations and `<folder>/.vscode/launch.json`

/// Resolves a configuration given by name against cached provider
/// configurations and `<folder>/.vscode/launch.json`.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	FolderURI: Option<&Url>,

	Configuration: Value,
) -> Value {
	if Configuration.get("type").and_then(Value::as_str).is_some() {
		return Configuration;
	}

	let Some(Name) = Configuration.get("name").and_then(Value::as_str) else {
		return Configuration;
	};

	if Name.is_empty() {
		return Configuration;
	}

	let Debug = &Environment.ApplicationState.Feature.Debug;

	let mut Candidates: Vec<Value> = Vec::new();

	#[cfg(not(feature = "ReactorDebug"))]
	{
		for (_, Cached) in
			Debug.ProvidedConfigurations.range_cloned::<String, _>(..)
		{
			match Cached {
				Value::Array(Items) => Candidates.extend(Items),

				Value::Object(_) => Candidates.push(Cached),

				_ => {},
			}
		}

		for (_, Cached) in
			Debug.ResolvedConfigurations.range_cloned::<String, _>(..)
		{
			if let Value::Object(_) = Cached {
				Candidates.push(Cached);
			}
		}
	}

	#[cfg(feature = "ReactorDebug")]
	Debug.Registry.Read(|Snapshot| {
		for (_, Cached) in &Snapshot.ProvidedConfigurations {
			match Cached {
				Value::Array(Items) => Candidates.extend(Items.iter().cloned()),

				Value::Object(_) => Candidates.push(Cached.clone()),

				_ => {},
			}
		}

		for (_, Cached) in &Snapshot.ResolvedConfigurations {
			if let Value::Object(_) = Cached {
				Candidates.push(Cached.clone());
			}
		}
	});

	if let Some(Found) = Candidates.into_iter().find(|Candidate| {
		Candidate.get("name").and_then(Value::as_str) == Some(Name)
			&& Candidate.get("type").and_then(Value::as_str).is_some()
	}) {
		return Found;
	}

	if let Some(Folder) = FolderURI {
		if Folder.scheme() == "file" {
			if let Ok(Base) = Folder.to_file_path() {
				if let Ok(Text) = std::fs::read_to_string(
					&Base.join(".vscode").join("launch.json"),
				) {
					if let Ok(Parsed) =
						serde_json::from_str::<Value>(&StripJSONC::Fn(&Text))
					{
						if let Some(Items) = Parsed
							.get("configurations")
							.and_then(Value::as_array)
						{
							if let Some(Found) =
								Items.iter().find(|Candidate| {
									Candidate
										.get("name")
										.and_then(Value::as_str)
										== Some(Name)
										&& Candidate
											.get("type")
											.and_then(Value::as_str)
											.is_some()
								}) {
								return Found.clone();
							}
						}
					}
				}
			}
		}
	}

	Configuration
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
use super::StripJSONC;
