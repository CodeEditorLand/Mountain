//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::ReplaySCMGroups: emit retained SCM resource groups
//!

/// Emit `sky://scm/registerGroup` for every retained group.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn::Fn` passes the
/// Tauri handle's `emit`, the tests pass a listener that re-enters the state.
///
/// The payloads are collected while the guard is held and emitted after it
/// is released. Tauri delivers an event on the emitting thread, so a
/// listener that reads `SourceControlManagementGroups` - the live
/// `register_scm_resource_group` handler does - would otherwise deadlock
/// against this function's own guard.
pub(super) fn Fn<F>(
	Groups:&BBTreeMap<u64, HashMap<String, Group::Struct>>,

	ProviderIdentifierByHandle:&HashMap<u64, String>,

	Emit:F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	let mut Count:usize = 0;

	let mut Payloads:Vec<Value> = Vec::new();

	let _ = Groups.scan::<u64, ()>(.., |ProviderHandle, GroupsByID| {
		let SCMID = ProviderIdentifierByHandle
			.get(ProviderHandle)
			.cloned()
			.unwrap_or_else(|| "git".to_string());

		for (GroupID, GroupDto) in GroupsByID.iter() {
			Payloads.push(serde_json::json!({
				"groupHandle": format!("{}/{}", ProviderHandle, GroupID),
				"groupId": GroupID,
				"label": GroupDto.Label,
				"scmHandle": *ProviderHandle,
				"scmId": SCMID,
			}));
		}

		std::ops::ControlFlow::Continue(())
	});

	for Payload in Payloads {
		if Emit("sky://scm/registerGroup", Payload) {
			Count += 1;
		}
	}

	Count
}

use std::collections::HashMap;

use bbtree::BBTreeMap;
use serde_json::Value;
use Common::SourceControlManagement::DTO::Group;
