//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ApplySkyTabSnapshot: diff and apply Sky tab snapshots

/// Diffs normalized `Groups` against the mirrored tab state, writes the new
/// mirror into `State`, and returns the ordered Cocoon notifications.
///
/// State machine: `TabOpened` (Sky snapshot entry) -> `InputResolved` (the
/// per-tab `input` descriptor is preserved on `TabSnapshot`, or omitted for a
/// legacy snapshot so Cocoon infers text/unknown) -> `Notified`
/// (`$acceptTabOperation` with `TAB_OPEN` / `TAB_UPDATE` / `TAB_MOVE` /
/// `TAB_CLOSE`, and `$acceptTabGroupUpdate` for the changed group only).
/// Active/moved/closed states reuse the resolved input; `TAB_UPDATE` is also
/// emitted when only `input` changed. Invariants:
/// - every tab id is the stable Sky id (or deterministic fallback) and is
///   reused across moves and updates;
/// - close/move/update operations always address a tab that exists in the
///   simulated model at the emitted index, and opens insert at a valid index;
/// - group operations address an existing group and are emitted only for the
///   group whose `isActive` or `viewColumn` changed, so ext-host
///   `onDidChangeTabGroups` reports the changed group only;
/// - a full `$acceptTabsChanged` resync is emitted only when the group set or
///   order changes (or on the first snapshot), matching vanilla's
///   rebuild-on-group-structure model.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	State:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Struct,

	Groups:&[Value],
) -> Vec<(String, Value)> {

	let mut Notifications:Vec<(String, Value)> = Vec::new();

	let mut OldGroups:Vec<Value> = State.Groups.Values();

	OldGroups.sort_by_key(|Group| {
		Group.get("index").and_then(Value::as_i64).unwrap_or(i64::MAX)
	});

	let OldGroupIDs:Vec<String> = OldGroups
		.iter()
		.map(|Group| {
			Group.get("id").and_then(Value::as_str).unwrap_or("").to_string()
		})
		.collect();

	if OldGroupIDs != {
		let Eliminated:Vec<String> = Groups
			.iter()
			.map(|Group| {
				Group
					.get("groupId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string()
			})
			.collect();

		Eliminated
	} || OldGroupIDs.is_empty()

	{
		// Group added / removed / reordered (or first sync): vanilla rebuilds
		// the whole model, so send one `$acceptEditorTabModel` resync.
		for Key in State.Tabs.Keys() {
			crate::MainThreadWriteSync!(State.Tabs, Remove(&Key));
		}

		for Key in State.Groups.Keys() {
			crate::MainThreadWriteSync!(State.Groups, Remove(&Key));
		}

		let mut DTOGroups:Vec<Value> = Vec::with_capacity(Groups.len());

		for (GroupPos, Group) in Groups.iter().enumerate() {
			let GroupID = Group
				.get("groupId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let IsActive =
				Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

			let ViewColumn = Group
				.get("viewColumn")
				.and_then(Value::as_i64)
				.unwrap_or(GroupPos as i64);

			let Tabs:Vec<TabSnapshot> = Group
				.get("tabs")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
				.iter()
				.map(TabSnapshotOf)
				.collect();

			DTOGroups.push(TabGroupSnapshotDTO(
				&GroupID, IsActive, ViewColumn, &Tabs,
			));

			let TabRefs:Vec<Value> = Tabs
				.iter()
				.map(
					|Tab| json!({ "id": Tab.ID, "label": Tab.Label, "uri": Tab.URI }),
				)
				.collect();

			crate::MainThreadWriteSync!(
				State.Groups,

				Insert(
					GroupID.clone(),

					json!({
						"active": IsActive,
						"activeTab": Tabs
					.iter()
					.find(|Tab| Tab.IsActive)
					.map(
						|Tab| json!({ "id": Tab.ID, "label": Tab.Label, "uri": Tab.URI }),
					)
					.unwrap_or(Value::Null),
						"id": GroupID,
						"index": GroupPos,
						"isActive": IsActive,
						"tabs": TabRefs,
						"viewColumn": ViewColumn + 1,
					}),
				)
			);

			for (TabIndex, Tab) in Tabs.iter().enumerate() {
				crate::MainThreadWriteSync!(
					State.Tabs,

					Insert(
						Tab.ID.clone(),

						TabStateEntry(Tab, &GroupID, TabIndex),
					)
				);
			}
		}

		Notifications.push((
			"$acceptTabsChanged".to_string(),

			json!({ "groups": DTOGroups }),
		));

		return Notifications;
	}

	// Same group set and order: emit granular per-tab and per-group updates.
	for (GroupPos, Group) in Groups.iter().enumerate() {
		let GroupID = Group
			.get("groupId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let NewIsActive =
			Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

		let NewViewColumn = Group
			.get("viewColumn")
			.and_then(Value::as_i64)
			.unwrap_or(GroupPos as i64);

		let OldGroup = &OldGroups[GroupPos];

		let mut OldTabValues:Vec<Value> = State
			.Tabs
			.Values()
			.into_iter()
			.filter(|Tab| {
				Tab.get("groupId").and_then(Value::as_str)

					== Some(GroupID.as_str())
			})
			.collect();

		OldTabValues.sort_by_key(|Tab| {
			Tab.get("index").and_then(Value::as_i64).unwrap_or(i64::MAX)
		});

		let OldTabs:Vec<TabSnapshot> =
			OldTabValues.iter().map(TabSnapshotOf).collect();

		let NewTabs:Vec<TabSnapshot> = Group
			.get("tabs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default()
			.iter()
			.map(TabSnapshotOf)
			.collect();

		let mut Current:Vec<String> =
			OldTabs.iter().map(|Tab| Tab.ID.clone()).collect();

		// 1. Closes, descending old index so every operation index stays valid.
		for Index in (0..OldTabs.len()).rev() {
			let Tab = &OldTabs[Index];

			if NewTabs.iter().any(|NewTab| NewTab.ID == Tab.ID) {
				continue;
			}

			Notifications.push((
				"$acceptTabOperation".to_string(),

				json!({
					"groupId": GroupID,
					"index": Index,
					"kind": 1,
					"tabDto": TabSnapshotDTO(Tab),
				}),
			));

			Current.remove(Index);
		}

		// 2. Moves of surviving tabs into their new relative order.
		let Survivors:Vec<String> = NewTabs
			.iter()
			.filter(|NewTab| {
				OldTabs.iter().any(|OldTab| OldTab.ID == NewTab.ID)
			})
			.map(|Tab| Tab.ID.clone())
			.collect();

		for (TargetIndex, TabID) in Survivors.iter().enumerate() {
			let CurrentIndex = Current
				.iter()
				.position(|Each| Each == TabID)
				.unwrap_or(TargetIndex);

			if CurrentIndex == TargetIndex {
				continue;
			}

			let Tab = NewTabs
				.iter()
				.find(|Tab| &Tab.ID == TabID)
				.or_else(|| OldTabs.iter().find(|Tab| &Tab.ID == TabID));

			let Some(Tab) = Tab else {
				continue;
			};

			Notifications.push((
				"$acceptTabOperation".to_string(),

				json!({
					"groupId": GroupID,
					"index": TargetIndex,
					"kind": 3,
					"oldIndex": CurrentIndex,
					"tabDto": TabSnapshotDTO(Tab),
				}),
			));

			let Moved = Current.remove(CurrentIndex);

			Current.insert(TargetIndex.min(Current.len()), Moved);
		}

		// 3. Opens at their final indices.
		for (TargetIndex, Tab) in NewTabs.iter().enumerate() {
			if OldTabs.iter().any(|OldTab| OldTab.ID == Tab.ID) {
				continue;
			}

			Notifications.push((
				"$acceptTabOperation".to_string(),

				json!({
					"groupId": GroupID,
					"index": TargetIndex,
					"kind": 0,
					"tabDto": TabSnapshotDTO(Tab),
				}),
			));

			if TargetIndex <= Current.len() {
				Current.insert(TargetIndex, Tab.ID.clone());
			} else {
				Current.push(Tab.ID.clone());
			}
		}

		// 4. Field / active updates for tabs present before and after.
		let AnyNewActive = NewTabs.iter().any(|Tab| Tab.IsActive);

		for Tab in NewTabs.iter() {
			let Some(Old) = OldTabs.iter().find(|OldTab| OldTab.ID == Tab.ID)

			else {
				continue;
			};

			if !((Tab.IsActive && !Old.IsActive)
				|| (Old.IsActive && !Tab.IsActive && !AnyNewActive)
				|| (Tab.Label != Old.Label
					|| Tab.URI != Old.URI
					|| Tab.Input != Old.Input
					|| Tab.IsDirty != Old.IsDirty
					|| Tab.IsPinned != Old.IsPinned
					|| Tab.IsPreview != Old.IsPreview))

			{
				continue;
			}

			Notifications.push((
				"$acceptTabOperation".to_string(),

				json!({
					"groupId": GroupID,
					"index": Current.iter().position(|Each| Each == &Tab.ID).unwrap_or(0),
					"kind": 2,
					"tabDto": TabSnapshotDTO(Tab),
				}),
			));
		}

		// 5. Precise group-level update: only the group whose active flag or
		// view column changed receives `$acceptTabGroupUpdate`, so ext-host
		// `onDidChangeTabGroups` reports just that group.
		let BecameActive = NewIsActive
			&& !OldGroup
				.get("isActive")
				.or_else(|| OldGroup.get("active"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

		let ViewChanged = NewViewColumn
			!= OldGroup
				.get("viewColumn")
				.and_then(Value::as_i64)
				.map(|Column| Column.saturating_sub(1).max(0))
				.unwrap_or(GroupPos as i64);

		if BecameActive || ViewChanged {
			Notifications.push((
				"$acceptTabGroupUpdate".to_string(),

				TabGroupSnapshotDTO(
					&GroupID,

					NewIsActive,

					NewViewColumn,

					&NewTabs,
				),
			));
		}

		// 6. Commit the new mirror for this group.
		for Key in State.Tabs.Keys() {
			let Belongs = State
				.Tabs
				.Get(&Key)
				.and_then(|Tab| {
					Tab.get("groupId")
						.and_then(Value::as_str)
						.map(|Text| Text == GroupID.as_str())
				})
				.unwrap_or(false);

			if Belongs {
				crate::MainThreadWriteSync!(State.Tabs, Remove(&Key));
			}
		}

		for (TabIndex, Tab) in NewTabs.iter().enumerate() {
			crate::MainThreadWriteSync!(
				State.Tabs,

				Insert(Tab.ID.clone(), TabStateEntry(Tab, &GroupID, TabIndex),)
			);
		}

		let TabRefs:Vec<Value> = NewTabs
			.iter()
			.map(
				|Tab| json!({ "id": Tab.ID, "label": Tab.Label, "uri": Tab.URI }),
			)
			.collect();

		crate::MainThreadWriteSync!(
			State.Groups,

			Insert(
				GroupID.clone(),

				json!({
					"active": NewIsActive,
					"activeTab": NewTabs
				.iter()
				.find(|Tab| Tab.IsActive)
				.map(
					|Tab| json!({ "id": Tab.ID, "label": Tab.Label, "uri": Tab.URI }),
				)
				.unwrap_or(Value::Null),
					"id": GroupID,
					"index": GroupPos,
					"isActive": NewIsActive,
					"tabs": TabRefs,
					"viewColumn": NewViewColumn + 1,
				}),
			)
		);
	}

	Notifications
}

use serde_json::{Value, json};

use super::{
	TabGroupSnapshotDTO::Fn as TabGroupSnapshotDTO,
	TabSnapshot::Struct as TabSnapshot,
	TabSnapshotDTO::Fn as TabSnapshotDTO,
	TabSnapshotOf::Fn as TabSnapshotOf,
	TabStateEntry::Fn as TabStateEntry,
};
