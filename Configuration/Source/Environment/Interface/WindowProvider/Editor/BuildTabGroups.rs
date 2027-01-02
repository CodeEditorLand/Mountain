//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::BuildTabGroups: builds the complete tab/group state from the editor registry, deriving tabs from the tracked editors when the tab registry is empty

/// Builds the complete tab/group state from the editor registry, deriving tabs
/// from the tracked editors when the tab registry is empty.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,
) -> Window::DTO::Tab::TabGroups::TabTabGroups {
	let Editors = &Environment.ApplicationState.Feature.MainThread.Editors;

	let ActiveURI =
		Environment.ApplicationState.Workspace.GetActiveDocumentURI();

	let EditorList = StoredEditors::Fn(Environment, ActiveURI.as_deref());

	let mut TabsByID: BBTreeMap<String, Window::DTO::Tab::Tab::TabTab> =
		BBTreeMap::new();

	for Key in Editors.Tabs.Keys() {
		if let Some(Stored) = Editors.Tabs.Get(&Key) {
			TabsByID.insert(Key.clone(), TabFromStored::Fn(&Key, &Stored));
		}
	}

	if TabsByID.is_empty() {
		for Editor in EditorList.iter() {
			TabsByID.insert(
				Editor.DocumentURI.to_string(),
				TabFromEditor::Fn(Editor),
			);
		}
	}

	let mut Groups: Vec<Window::DTO::Tab::TabGroup::TabTabGroup> = Vec::new();

	let mut AnyGroupActive = false;

	for GroupKey in Editors.Groups.Keys() {
		let Some(Stored) = Editors.Groups.Get(&GroupKey) else {
			continue;
		};

		let IsActive =
			Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

		if IsActive {
			AnyGroupActive = true;
		}

		let ViewColumn =
			Stored.get("viewColumn").and_then(Value::as_u64).unwrap_or(1)
				as u32;

		let mut GroupTabs = Vec::new();

		if let Some(IDs) = Stored.get("tabs").and_then(Value::as_array) {
			for ID in IDs {
				if let Some(Tab) = TabsByID.get(
					&(match ID {
						Value::String(Text) => Text.clone(),

						Value::Number(Number) => Number.to_string(),

						Value::Object(Object) => {
							Object
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string()
						},

						_ => String::new(),
					}),
				) {
					GroupTabs.push(Tab.clone());
				}
			}
		}

		Groups.push(Window::DTO::Tab::TabGroup::TabTabGroup {
			IsActive,
			ViewColumn,
			Tabs: GroupTabs,
		});
	}

	if Groups.is_empty() {
		Groups.push(Window::DTO::Tab::TabGroup::TabTabGroup {
			IsActive: true,

			ViewColumn: 1,

			Tabs: {
				let Eliminated: Vec<Window::DTO::Tab::Tab::TabTab> =
					TabsByID.values().cloned().collect();

				Eliminated
			},
		});
	}

	if !AnyGroupActive {
		if let Some(First) = Groups.first_mut() {
			First.IsActive = true;
		}
	}

	if Groups.iter().all(|Group| Group.Tabs.is_empty()) && !TabsByID.is_empty()
	{
		let AllTabs: Vec<Window::DTO::Tab::Tab::TabTab> =
			TabsByID.values().cloned().collect();

		let TargetIndex =
			Groups.iter().position(|Group| Group.IsActive).unwrap_or(0);

		Groups[TargetIndex].Tabs = AllTabs;
	}

	let ActiveTabGroup =
		Groups.iter().find(|Group| Group.IsActive).cloned().unwrap_or_else(
			|| {
				Window::DTO::Tab::TabGroup::TabTabGroup {
					IsActive: true,

					ViewColumn: 1,

					Tabs: Vec::new(),
				}
			},
		);

	Window::DTO::Tab::TabGroups::TabTabGroups { All: Groups, ActiveTabGroup }
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use bbtree::unsync::BBTreeMap;

use super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	StoredEditors,
	TabFromEditor,
	TabFromStored,
};
