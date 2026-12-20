//! # Mountain::IPC::WindServiceHandlers::UserDataProfiles: profile channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `userDataProfiles` channel methods the vanilla workbench calls:
//!   `getProfiles`, `createNamedProfile(name, options)`, `createProfile(id,
//!   name, options, workspaceIdentifier)`,
//!   `createTransientProfile(workspaceIdentifier)`,
//!   `setProfileForWorkspace(workspaceIdentifier, profile)`,
//!   `removeProfile(profile)`, `updateProfile(profile, updateOptions)`,
//!   `resetWorkspaces`, `cleanUp`, `cleanUpTransientProfiles`; unknown
//!   `userDataProfiles:*` commands return `None`.
//! - `MUST` keep the built-in `default` profile present and unremovable; every
//!   other profile is stored under its id in insertion order (`BBTreeMap`).
//! - `MUST` refuse `createProfile` with an existing id and any command with
//!   malformed arguments (`Err("<method>: ...")`).
//! - `Clear()` drops every profile except `default` (tests).
//!
//! ## Limits
//!
//! - Profiles are process-local: Mountain does not persist profiles across
//!   restarts and does not copy profile directories on disk.
//! - `updateProfile` merges `name` and `workspaces` only; other fields are kept
//!   as stored.
//! - `cleanUp` removes transient profiles and leaves workspace associations
//!   pointing at removed ids untouched.

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

/// In-memory profile registry: profiles by id plus workspace associations.
struct Registry {
	Profiles:BBTreeMap<String, Value>,

	/// Profile ids in insertion order (lists `Profiles`).
	Order:Vec<String>,

	Workspace_Profiles:BBTreeMap<String, String>,

	Transient:Vec<String>,
}

impl Registry {
	fn New() -> Self {
		let mut Profiles = BBTreeMap::new();

		let _ = Profiles.insert("default".to_string(), Default_Profile());

		Self {
			Profiles,

			Order:vec!["default".to_string()],

			Workspace_Profiles:BBTreeMap::new(),

			Transient:Vec::new(),
		}
	}

	fn List(&self) -> Vec<Value> {
		self.Order
			.iter()
			.filter_map(|Id| self.Profiles.get(Id).cloned())
			.collect()
	}
}

/// Location directory for profile data (informational; not created).
fn Profiles_Root() -> String {
	dirs::data_dir()
		.map(|Data| Data.join("Land/profiles").to_string_lossy().to_string())
		.unwrap_or_else(|| "profiles".to_string())
}

/// The built-in `default` profile.
fn Default_Profile() -> Value {
	json!({
		"id": "default",
		"isDefault": true,
		"location": {
			"path": format!("{}/default", Profiles_Root()),
			"scheme": "file",
		},
		"name": "Default",
		"transient": false,
		"workspaces": [],
	})
}

/// The process-wide profile registry.
fn State() -> &'static Mutex<Registry> {
	static Profiles:OnceLock<Mutex<Registry>> = OnceLock::new();

	Profiles.get_or_init(|| Mutex::new(Registry::New()))
}

/// Drops every non-default profile and workspace association (tests).
pub fn Clear() {
	if let Ok(mut Registry) = State().lock() {
		*Registry = Registry::New();
	}
}

/// Builds a profile object for `Id`.
fn Profile_Of(Id:&str, Name:&str, Transient:bool) -> Value {
	json!({
		"id": Id,
		"isDefault": false,
		"location": {
			"path": format!("{}/{}", Profiles_Root(), Id),
			"scheme": "file",
		},
		"name": Name,
		"transient": Transient,
		"workspaces": [],
	})
}

/// Extracts the profile id from a string or `{ id }` object.
fn Id_Of(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Id) if !Id.is_empty() => Some(Id.clone()),

		Value::Object(Object) => {
			Object
				.get("id")
				.and_then(Value::as_str)
				.filter(|Id| !Id.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Extracts the profile name from a string or `{ name }` object.
fn Name_Of(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Name) if !Name.is_empty() => Some(Name.clone()),

		Value::Object(Object) => {
			Object
				.get("name")
				.and_then(Value::as_str)
				.filter(|Name| !Name.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Dispatches one `userDataProfiles:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,
	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	let Method = Command.trim_start_matches("userDataProfiles:");

	let Ok(mut Guard) = State().lock() else {
		return Some(Err(format!("{}: profile registry unavailable", Method)));
	};

	match Method {
		"getProfiles" => Some(Ok(Value::Array(Guard.List()))),

		"createNamedProfile" => {
			let Some(Name) = Arguments.first().and_then(Name_Of) else {
				return Some(Err(
					"createNamedProfile: name must be a non-empty string"
						.to_string(),
				));
			};

			let Transient = Arguments
				.get(1)
				.and_then(|Options| Options.get("transient"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let Id = uuid::Uuid::new_v4().simple().to_string();

			let Profile = Profile_Of(&Id, &Name, Transient);

			let _ = Guard.Profiles.insert(Id.clone(), Profile.clone());

			Guard.Order.push(Id.clone());

			if Transient {
				Guard.Transient.push(Id);
			}

			Some(Ok(Profile))
		},

		"createProfile" => {
			let Some(Id) = Arguments.first().and_then(Id_Of) else {
				return Some(Err(
					"createProfile: id must be a non-empty string".to_string(),
				));
			};

			let Name = Arguments
				.get(1)
				.and_then(Name_Of)
				.unwrap_or_else(|| Id.clone());

			if Guard.Profiles.contains_key(&Id) {
				return Some(Err(format!(
					"createProfile: profile '{}' already exists",
					Id
				)));
			}

			let Transient = Arguments
				.get(2)
				.and_then(|Options| Options.get("transient"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let mut Profile = Profile_Of(&Id, &Name, Transient);

			if let Some(Workspace) = Arguments
				.get(3)
				.and_then(Value::as_str)
				.filter(|W| !W.is_empty())
			{
				Profile["workspaces"] = json!([Workspace]);

				let _ = Guard
					.Workspace_Profiles
					.insert(Workspace.to_string(), Id.clone());
			}

			let _ = Guard.Profiles.insert(Id.clone(), Profile.clone());

			Guard.Order.push(Id.clone());

			if Transient {
				Guard.Transient.push(Id);
			}

			Some(Ok(Profile))
		},

		"createTransientProfile" => {
			let Id = uuid::Uuid::new_v4().simple().to_string();

			let mut Profile =
				Profile_Of(&Id, &format!("Transient {}", Id), true);

			if let Some(Workspace) = Arguments
				.first()
				.and_then(Value::as_str)
				.filter(|W| !W.is_empty())
			{
				Profile["workspaces"] = json!([Workspace]);

				let _ = Guard
					.Workspace_Profiles
					.insert(Workspace.to_string(), Id.clone());
			}

			let _ = Guard.Profiles.insert(Id.clone(), Profile.clone());

			Guard.Order.push(Id.clone());

			Guard.Transient.push(Id);

			Some(Ok(Profile))
		},

		"setProfileForWorkspace" => {
			let Some(Workspace) = Arguments
				.first()
				.and_then(Value::as_str)
				.filter(|Workspace| !Workspace.is_empty())
			else {
				return Some(Err(
					"setProfileForWorkspace: workspace must be a non-empty \
					 string"
						.to_string(),
				));
			};

			let Some(Id) = Arguments.get(1).and_then(Id_Of) else {
				return Some(Err(
					"setProfileForWorkspace: profile id required".to_string(),
				));
			};

			let _ = Guard.Workspace_Profiles.insert(Workspace.to_string(), Id);

			Some(Ok(Value::Null))
		},

		"removeProfile" => {
			let Some(Id) = Arguments.first().and_then(Id_Of) else {
				return Some(Err(
					"removeProfile: profile id required".to_string()
				));
			};

			if Id == "default" {
				return Some(Err("removeProfile: default profile is \
					unremovable"
					.to_string()));
			}

			let _ = Guard.Profiles.remove(&Id);

			Guard.Order.retain(|Each| Each != &Id);

			Guard.Transient.retain(|Each| Each != &Id);

			Some(Ok(Value::Null))
		},

		"updateProfile" => {
			let Some(Id) = Arguments.first().and_then(Id_Of) else {
				return Some(Err(
					"updateProfile: profile id required".to_string()
				));
			};

			let Some(Stored) = Guard.Profiles.get(&Id).cloned() else {
				return Some(Err(format!(
					"updateProfile: profile '{}' not found",
					Id
				)));
			};

			let mut Updated = Stored;

			if let Some(Name) = Arguments.get(1).and_then(Name_Of) {
				Updated["name"] = json!(Name);
			}

			if let Some(Workspaces) = Arguments
				.get(1)
				.and_then(|Options| Options.get("workspaces"))
				.and_then(Value::as_array)
			{
				Updated["workspaces"] = Value::Array(Workspaces.clone());
			}

			let _ = Guard.Profiles.insert(Id, Updated.clone());

			Some(Ok(Updated))
		},

		"resetWorkspaces" => {
			Guard.Workspace_Profiles.clear();

			Some(Ok(Value::Null))
		},

		"cleanUp" | "cleanUpTransientProfiles" => {
			let Transient = Guard.Transient.clone();

			for Id in Transient {
				let _ = Guard.Profiles.remove(&Id);

				Guard.Order.retain(|Each| Each != &Id);
			}

			Guard.Transient.clear();

			Some(Ok(Value::Null))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Profiles_Create_Update_Remove_And_Clean_Up() {
		Clear();

		let Named =
			Route("userDataProfiles:createNamedProfile", &[json!("Work")])
				.expect("named arm")
				.expect("named ok");

		let Id = Named["id"].as_str().expect("id").to_string();

		assert_eq!(Named["name"], json!("Work"));

		assert_eq!(
			Route("userDataProfiles:getProfiles", &[])
				.expect("list arm")
				.expect("list ok")
				.as_array()
				.expect("array")
				.len(),
			2
		);

		assert!(
			Route("userDataProfiles:createProfile", &[json!(Id), json!("Dup")])
				.expect("dup arm")
				.is_err()
		);

		let Updated = Route(
			"userDataProfiles:updateProfile",
			&[json!({ "id": Id }), json!({ "name": "Work 2" })],
		)
		.expect("update arm")
		.expect("update ok");

		assert_eq!(Updated["name"], json!("Work 2"));

		assert!(
			Route("userDataProfiles:removeProfile", &[json!("default")])
				.expect("remove default arm")
				.is_err()
		);

		let Transient = Route(
			"userDataProfiles:createTransientProfile",
			&[json!("file:///tmp/ws")],
		)
		.expect("transient arm")
		.expect("transient ok");

		assert_eq!(Transient["transient"], json!(true));

		Route("userDataProfiles:cleanUpTransientProfiles", &[])
			.expect("cleanup arm")
			.expect("cleanup ok");

		let Remaining = Route("userDataProfiles:getProfiles", &[])
			.expect("list arm")
			.expect("list ok");

		assert_eq!(
			Remaining.as_array().expect("array").len(),
			2,
			"default + Work remain after transient cleanup"
		);

		Route("userDataProfiles:removeProfile", &[json!(Id)])
			.expect("remove arm")
			.expect("remove ok");

		assert_eq!(
			Route("userDataProfiles:getProfiles", &[])
				.expect("list arm")
				.expect("list ok")
				.as_array()
				.expect("array")
				.len(),
			1
		);

		assert!(Route("userDataProfiles:unknown", &[]).is_none());

		Clear();
	}
}
