//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test::ReplaySCMGroupsSurvivesAListenerThatReentersTheGuard: a replay of SCM groups survives a listener that re-enters the guard

/// `sky://scm/registerGroup` reaches the SCM provider, which records the
/// group in `SourceControlManagementGroups`. Tauri delivers the event to
/// listeners on the emitting thread, so the listener below runs inside
/// `emit`; if the replay still holds that guard, both wait forever.
#[tokio::test]
async fn Fn() {

	let Groups:GroupsState::Type = Arc::new(BBTreeMap::new());

	let _ = Groups.insert(
		7,

		HashMap::from([(
			"changes".to_string(),

			Group::Struct {
				Identifier:"changes".to_string(),
				Label:"Changes".to_string(),
				ProviderHandle:7,
			},
		)]),
	);

	let IdentifierByHandle = HashMap::from([(7u64, "git".to_string())]);

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerGroups = Arc::clone(&Groups);

		let _ = Sender.send(ReplaySCMGroups(
			&Groups,

			&IdentifierByHandle,

			|_Event, _Payload| {
				let _ = ListenerGroups.contains_key(&7);

				true
			},
		));
	});

	assert_eq!(
		tokio::time::timeout(Bound::Const, Receiver)
			.await
			.expect("replay held SourceControlManagementGroups across emit")
			.expect("replay thread panicked"),

		1
	);
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use Common::SourceControlManagement::DTO::Group;

use super::{
	super::ReplaySCMGroups::Fn as ReplaySCMGroups,
	Support::{Bound, GroupsState},
};
