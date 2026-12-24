//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::NormalizeSkyTabGroups: normalize Sky tab groups
//!

/// Normalizes Sky's tab snapshot into vanilla-shaped groups: `{ groupId,
/// isActive, viewColumn (0-based), index, tabs: [{ id, label, uri, isActive,
/// isDirty, isPinned, isPreview, input? }] }`; `input` is preserved verbatim
/// when Sky sends it.
///
/// Sky sends `viewColumn` 1-based (`group.index + 1`); an absent value falls
/// back to the group position. Tab ids supplied by Sky are preserved; a
/// deterministic fallback id is minted for legacy snapshots without one, and
/// duplicate ids within a group get an index suffix so operations stay
/// unambiguous.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(Payload:&Value) -> Vec<Value> {
	let Groups = Payload
		.get("groups")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Normalized:Vec<Value> = Vec::with_capacity(Groups.len());

	let mut ActiveGroupSeen = false;

	for (GroupIndex, Group) in Groups.iter().enumerate() {
		let RawID = Group.get("id").map(TabIdText).unwrap_or_default();

		let GroupID = match RawID.is_empty() {
			true => format!("group-{}", GroupIndex),

			false => RawID,
		};

		let mut IsActive =
			Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

		if IsActive {
			match ActiveGroupSeen {
				true => IsActive = false,

				false => ActiveGroupSeen = true,
			}
		}

		let ViewColumn = match Group.get("viewColumn").and_then(Value::as_i64) {
			Some(Column) => Column.saturating_sub(1).max(0),

			None => GroupIndex as i64,
		};

		let RawTabs = Group
			.get("tabs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut Used:Vec<String> = Vec::new();

		let mut Tabs:Vec<Value> = Vec::with_capacity(RawTabs.len());

		for (TabIndex, Tab) in RawTabs.iter().enumerate() {
			let Explicit = Tab.get("id").map(TabIdText).unwrap_or_default();

			let Uri = Tab.get("uri").and_then(Value::as_str).unwrap_or("");

			let Label = Tab.get("label").and_then(Value::as_str).unwrap_or("");

			let EditorID =
				Tab.get("editorId").and_then(Value::as_str).unwrap_or("");

			let TypeID =
				Tab.get("typeId").and_then(Value::as_str).unwrap_or("");

			let Base = match (EditorID.is_empty(), Uri.is_empty()) {
				(false, false) => {
					format!("{}~{}-{}-{}", GroupID, EditorID, TypeID, Uri)
				},

				(false, true) => {
					format!("{}~{}-{}-{}", GroupID, EditorID, TypeID, Label)
				},

				(true, false) => format!("{}~{}", GroupID, Uri),

				(true, true) => format!("{}~{}", GroupID, Label),
			};

			let mut ID = match Explicit.is_empty() {
				true => Base.clone(),

				false => Explicit,
			};

			let mut Suffix = TabIndex;

			while Used.iter().any(|Each| Each == &ID) {
				Suffix += 1;

				ID = format!("{}~{}", Base, Suffix);
			}

			Used.push(ID.clone());

			let Snapshot = TabSnapshotOf(Tab);

			let mut NormalizedTab = json!({
				"id": ID,
				"isActive": Snapshot.IsActive,
				"isDirty": Snapshot.IsDirty,
				"isPinned": Snapshot.IsPinned,
				"isPreview": Snapshot.IsPreview,
				"label": Snapshot.Label,
				"uri": Snapshot.Uri,
			});

			if let Some(Input) = &Snapshot.Input {
				NormalizedTab["input"] = Input.clone();
			}

			Tabs.push(NormalizedTab);
		}

		let mut TabActiveSeen = false;

		for Tab in Tabs.iter_mut() {
			let Active =
				Tab.get("isActive").and_then(Value::as_bool).unwrap_or(false);

			if !Active {
				continue;
			}

			match TabActiveSeen {
				true => {
					Tab["isActive"] = json!(false);
				},

				false => TabActiveSeen = true,
			}
		}

		Normalized.push(json!({
			"groupId": GroupID,
			"index": GroupIndex,
			"isActive": IsActive,
			"tabs": Tabs,
			"viewColumn": ViewColumn,
		}));
	}

	if !Normalized.is_empty() && !ActiveGroupSeen {
		Normalized[0]["isActive"] = json!(true);
	}

	Normalized
}

use serde_json::{Value, json};
use super::{TabIdText::Fn as TabIdText, TabSnapshotOf::Fn as TabSnapshotOf};
