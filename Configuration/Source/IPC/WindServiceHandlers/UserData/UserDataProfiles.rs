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

#[path = "UserDataProfiles/Registry.rs"]
mod Registry;

#[path = "UserDataProfiles/Profiles_Root.rs"]
mod Profiles_Root;

#[path = "UserDataProfiles/Profile_Location.rs"]
mod Profile_Location;

#[path = "UserDataProfiles/Default_Profile.rs"]
mod Default_Profile;

#[path = "UserDataProfiles/State.rs"]
mod State;

#[path = "UserDataProfiles/Clear.rs"]
mod Clear;

#[path = "UserDataProfiles/Profile_Of.rs"]
mod Profile_Of;

/// Dispatches one `userDataProfiles:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	let Method = Command.trim_start_matches("userDataProfiles:");

	let Ok(mut Guard) = State::Fn().lock() else {
		return Some(Err(format!("{}: profile registry unavailable", Method)));
	};

	match Method {
		"getProfiles" => Some(Ok(Value::Array(Guard.List()))),

		"createNamedProfile" => {
			let Some(Name) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of,
			) else {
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

			let ID = Hosted::Identity::UUID::Mint_Simple();

			let Profile = Profile_Of::Fn(&ID, &Name, Transient);

			let _ = Guard.Profiles.insert(ID.clone(), Profile.clone());

			Guard.Order.push(ID.clone());

			if Transient {
				Guard.Transient.push(ID);
			}

			Some(Ok(Profile))
		},

		"createProfile" => {
			let Some(ID) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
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

			let mut Profile = Profile_Of::Fn(&ID, &Name, Transient);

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
			let ID = Hosted::Identity::UUID::Mint_Simple();

			let mut Profile =
				Profile_Of::Fn(&ID, &format!("Transient {}", ID), true);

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

			let Some(ID) = Arguments.get(1).and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
				return Some(Err(
					"setProfileForWorkspace: profile id required".to_string(),
				));
			};

			// swallow-policy: justified: profile map insert returns the
			// replaced entry; not a failure
			let _ = Guard.Workspace_Profiles.insert(Workspace.to_string(), ID);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserDataProfiles:WorkspaceProfileSet",
				),
			))
		},

		"removeProfile" => {
			let Some(ID) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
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

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserDataProfiles:Removed",
				),
			))
		},

		"updateProfile" => {
			let Some(ID) = Arguments.first().and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of,
			) else {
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

			if let Some(Name) = Arguments.get(1).and_then(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of,
			) {
				Updated["name"] = json!(Name);
			}

			if let Some(Workspaces) = Arguments
				.get(1)
				.and_then(|Options| Options.get("workspaces"))
				.and_then(Value::as_array)

			{
				Updated["workspaces"] = Value::Array(Workspaces.clone());
			}

			// swallow-policy: justified: profile map insert returns the
			// replaced entry; not a failure
			let _ = Guard.Profiles.insert(ID, Updated.clone());

			Some(Ok(Updated))
		},

		"resetWorkspaces" => {
			Guard.Workspace_Profiles.clear();

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserDataProfiles:WorkspacesReset",
				),
			))
		},

		"cleanUp" | "cleanUpTransientProfiles" => {
			let Transient = Guard.Transient.clone();

			for ID in Transient {
				let _ = Guard.Profiles.remove(&ID);

				Guard.Order.retain(|Each| Each != &ID);
			}

			Guard.Transient.clear();

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UserDataProfiles:CleanedUp",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
#[path = "UserDataProfiles/Test.rs"]
mod Test;

use serde_json::{Value, json};

pub use Clear::Fn as Clear;
