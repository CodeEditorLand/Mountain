//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles: profile channel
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
			.filter_map(|ID| self.Profiles.get(ID).cloned())
			.collect()
	}
}

/// Location directory for profile data (informational; not created).
fn Profiles_Root() -> std::path::PathBuf {
	dirs::data_dir()
		.map(|Data| Data.join("Land").join("profiles"))
		.unwrap_or_else(|| std::path::PathBuf::from("profiles"))
}

/// Builds the URI payload object for one profile directory.
fn Profile_Location(Path:&std::path::Path) -> Value {
	crate::VSCode::base::common::uri::URI::file::Fn(Path.to_string_lossy())
}

/// The built-in `default` profile.
fn Default_Profile() -> Value {
	json!({
		"id": "default",
		"isDefault": true,
		"location": Profile_Location(&Profiles_Root().join("default")),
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

/// Builds a profile object for `ID`.
fn Profile_Of(ID:&str, Name:&str, Transient:bool) -> Value {
	json!({
		"id": ID,
		"isDefault": false,
		"location": Profile_Location(&Profiles_Root().join(ID)),
		"name": Name,
		"transient": Transient,
		"workspaces": [],
	})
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
			let Some(Name) =
				Arguments.first().and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of)
			else {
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

			let ID = uuid::Uuid::new_v4().simple().to_string();

			let Profile = Profile_Of(&ID, &Name, Transient);

			let _ = Guard.Profiles.insert(ID.clone(), Profile.clone());

			Guard.Order.push(ID.clone());

			if Transient {
				Guard.Transient.push(ID);
			}

			Some(Ok(Profile))
		},

		"createProfile" => {
			let Some(ID) = Arguments.first().and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Id_Of)
			else {
				return Some(Err(
					"createProfile: id must be a non-empty string".to_string(),
				));
			};

			let Name = Arguments
				.get(1)
				.and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of)
				.unwrap_or_else(|| ID.clone());

			if Guard.Profiles.contains_key(&ID) {
				return Some(Err(format!(
					"createProfile: profile '{}' already exists",
					ID
				)));
			}

			let Transient = Arguments
				.get(2)
				.and_then(|Options| Options.get("transient"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let mut Profile = Profile_Of(&ID, &Name, Transient);

			if let Some(Workspace) = Arguments
				.get(3)
				.and_then(Value::as_str)
				.filter(|W| !W.is_empty())
			{
				Profile["workspaces"] = json!([Workspace]);

				let _ = Guard
					.Workspace_Profiles
					.insert(Workspace.to_string(), ID.clone());
			}

			let _ = Guard.Profiles.insert(ID.clone(), Profile.clone());

			Guard.Order.push(ID.clone());

			if Transient {
				Guard.Transient.push(ID);
			}

			Some(Ok(Profile))
		},

		"createTransientProfile" => {
			let ID = uuid::Uuid::new_v4().simple().to_string();

			let mut Profile =
				Profile_Of(&ID, &format!("Transient {}", ID), true);

			if let Some(Workspace) = Arguments
				.first()
				.and_then(Value::as_str)
				.filter(|W| !W.is_empty())
			{
				Profile["workspaces"] = json!([Workspace]);

				let _ = Guard
					.Workspace_Profiles
					.insert(Workspace.to_string(), ID.clone());
			}

			let _ = Guard.Profiles.insert(ID.clone(), Profile.clone());

			Guard.Order.push(ID.clone());

			Guard.Transient.push(ID);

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

			let Some(ID) = Arguments.get(1).and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Id_Of)
			else {
				return Some(Err(
					"setProfileForWorkspace: profile id required".to_string(),
				));
			};

			let _ = Guard.Workspace_Profiles.insert(Workspace.to_string(), ID);

			Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New(
				"UserDataProfiles:WorkspaceProfileSet",
			)))
		},

		"removeProfile" => {
			let Some(ID) = Arguments.first().and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Id_Of)
			else {
				return Some(Err(
					"removeProfile: profile id required".to_string()
				));
			};

			if ID == "default" {
				return Some(Err("removeProfile: default profile is \
					unremovable"
					.to_string()));
			}

			let _ = Guard.Profiles.remove(&ID);

			Guard.Order.retain(|Each| Each != &ID);

			Guard.Transient.retain(|Each| Each != &ID);

			Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New(
				"UserDataProfiles:Removed",
			)))
		},

		"updateProfile" => {
			let Some(ID) = Arguments.first().and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Id_Of)
			else {
				return Some(Err(
					"updateProfile: profile id required".to_string()
				));
			};

			let Some(Stored) = Guard.Profiles.get(&ID).cloned() else {
				return Some(Err(format!(
					"updateProfile: profile '{}' not found",
					ID
				)));
			};

			let mut Updated = Stored;

			if let Some(Name) =
				Arguments.get(1).and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of)
			{
				Updated["name"] = json!(Name);
			}

			if let Some(Workspaces) = Arguments
				.get(1)
				.and_then(|Options| Options.get("workspaces"))
				.and_then(Value::as_array)
			{
				Updated["workspaces"] = Value::Array(Workspaces.clone());
			}

			let _ = Guard.Profiles.insert(ID, Updated.clone());

			Some(Ok(Updated))
		},

		"resetWorkspaces" => {
			Guard.Workspace_Profiles.clear();

			Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New(
				"UserDataProfiles:WorkspacesReset",
			)))
		},

		"cleanUp" | "cleanUpTransientProfiles" => {
			let Transient = Guard.Transient.clone();

			for ID in Transient {
				let _ = Guard.Profiles.remove(&ID);

				Guard.Order.retain(|Each| Each != &ID);
			}

			Guard.Transient.clear();

			Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::Struct::New(
				"UserDataProfiles:CleanedUp",
			)))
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

		let ID = Named["id"].as_str().expect("id").to_string();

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
			Route("userDataProfiles:createProfile", &[json!(ID), json!("Dup")])
				.expect("dup arm")
				.is_err()
		);

		assert_eq!(
			Route(
				"userDataProfiles:updateProfile",
				&[json!({ "id": ID }), json!({ "name": "Work 2" })],
			)
			.expect("update arm")
			.expect("update ok")["name"],
			json!("Work 2")
		);

		assert!(
			Route("userDataProfiles:removeProfile", &[json!("default")])
				.expect("remove default arm")
				.is_err()
		);

		assert_eq!(
			Route(
				"userDataProfiles:createTransientProfile",
				&[json!("file:///tmp/ws")],
			)
			.expect("transient arm")
			.expect("transient ok")["transient"],
			json!(true)
		);

		Route("userDataProfiles:cleanUpTransientProfiles", &[])
			.expect("cleanup arm")
			.expect("cleanup ok");

		assert_eq!(
			Route("userDataProfiles:getProfiles", &[])
				.expect("list arm")
				.expect("list ok")
				.as_array()
				.expect("array")
				.len(),
			2,
			"default + Work remain after transient cleanup"
		);

		Route("userDataProfiles:removeProfile", &[json!(ID)])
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
