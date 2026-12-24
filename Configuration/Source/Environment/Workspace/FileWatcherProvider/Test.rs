//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Test: tests

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::Trait as _,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;
use super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::State::Watchers::DedupKey::Type as DedupKey;

	use super::*;

	#[test]
	fn Watcher_Maps_Accept_Heap_Keys() {
		let Dedup:Arc<Mutex<BBTreeMap<DedupKey, String>>> =
			Arc::new(Mutex::new(BBTreeMap::new()));

		let Key:DedupKey = (
			PathBuf::from("/tmp/land-watcher-test"),
			true,
			Some("**/*.rs".to_string()),
		);

		{
			let mut Guard = Dedup.lock().expect("dedup lock");

			let _ = Guard.insert(Key.clone(), "primary".to_string());

			assert_eq!(Guard.get(&Key).map(String::as_str), Some("primary"));

			assert_eq!(
				Guard.remove(&Key).as_deref(),
				Some("primary"),
				"heap-keyed dedup index must remove"
			);

			assert!(Guard.is_empty());
		}

		{
			let mut Guard = {
				let Eliminated:Arc<Mutex<BBTreeMap<String, Vec<String>>>> =
					Arc::new(Mutex::new(BBTreeMap::new()));

				Eliminated
			}
			.lock()
			.expect("aliases lock");

			let _ =
				Guard.insert("primary".to_string(), vec!["alias".to_string()]);

			assert_eq!(
				Guard.get("primary").map(Vec::len),
				Some(1),
				"string-keyed aliases map must store and read"
			);
		}
	}
