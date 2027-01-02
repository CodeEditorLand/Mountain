//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::InsertDottedEntry: splits one dotted configuration key into nested object nodes and merges `Entry` into the leaf

/// Splits one dotted configuration key into nested object nodes and merges
/// `Entry` into the leaf. Mirrors vanilla `addToValueTree`
/// (`configuration.ts:278-313`): a missing intermediate becomes an object, an
/// existing object is descended into, an array is traversed by numeric index
/// (its JSON-visible own elements), and a `null` or scalar intermediate makes
/// the dotted key a conflict that is ignored. Non-dotted keys merge object
/// values recursively; scalars and arrays replace the existing value.
pub(crate) fn Fn(Tree: &mut Map<String, Value>, Key: &str, Entry: Value) {
	Insert(
		Tree,
		&{
			let Eliminated: Vec<&str> = Key.split('.').collect();

			Eliminated
		},
		Entry,
	);
}

/// Inserts `Entry` at the remaining `Segments` inside `Tree`.
fn Insert(Tree: &mut Map<String, Value>, Segments: &[&str], Entry: Value) {
	let Some((Head, Rest)) = Segments.split_first() else {
		return;
	};

	if Rest.is_empty() {
		match Tree.get_mut(*Head) {
			Some(Existing) => MergeValues(Existing, Entry),

			None => {
				Tree.insert((*Head).to_string(), Entry);
			},
		}

		return;
	}

	Descend(
		Tree.entry((*Head).to_string())
			.or_insert_with(|| Value::Object(Map::new())),
		Rest,
		Entry,
	);
}

/// Continues insertion below an existing intermediate node.
fn Descend(Child: &mut Value, Rest: &[&str], Entry: Value) {
	let Some((Head, Tail)) = Rest.split_first() else {
		return;
	};

	match Child {
		Value::Object(Next) => Insert(Next, Rest, Entry),

		Value::Array(Items) => {
			let Some(Index) = ArrayIndex(Head) else {
				// Vanilla attaches a named property to the array; JSON has
				// no representation for it, so the dotted key is ignored.
				return;
			};

			if Index >= Items.len() {
				// JavaScript arrays become sparse and serialize the holes
				// as `null`.
				Items.resize(Index + 1, Value::Null);
			}

			if Tail.is_empty() {
				Items[Index] = Entry;
			} else {
				Descend(&mut Items[Index], Tail, Entry);
			}
		},

		// `null` and non-object scalars: vanilla reports a conflict and
		// ignores the dotted key, leaving the existing node untouched.
		_ => {},
	}
}

/// Returns the array index named by `Segment` when it is a canonical
/// JavaScript array index (`0` or digits without a leading zero).
fn ArrayIndex(Segment: &str) -> Option<usize> {
	if Segment.is_empty()
		|| (Segment.len() > 1 && Segment.starts_with('0'))
		|| !Segment.bytes().all(|Byte| Byte.is_ascii_digit())
	{
		return None;
	}

	Segment.parse::<usize>().ok()
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::MergeValues::Fn as MergeValues;
