//! # LibraryMountain::ExtensionManagement::Enablement::Delta::Sync: Sync

/// Diff the current disabled set against what the extension host holds and
/// send the matching `$deltaExtensions`.
pub fn Fn(Environment:&MountainEnvironment) {
	let New = Disabled::Fn(Environment);

	let Old = match Applied::Const.lock() {
		Ok(Guard) => Guard.clone(),

		Err(_) => None,
	};

	let Old = M!(Let_Some(Old, Old, {
		Remember::Fn(Environment);

		return;
	}));

	if Old == New {
		return;
	}

	let mut ToRemove:Vec<Value> = Vec::new();

	let mut ToAdd:Vec<Value> = Vec::new();

	for ID in &New {
		if !Old.contains(ID) {
			match Extension_Value::Fn(Environment, ID) {
				Some(Each) => ToRemove.push(Each),

				None => {},
			}
		}
	}

	for ID in &Old {
		if !New.contains(ID) {
			match Extension_Value::Fn(Environment, ID) {
				Some(Each) => ToAdd.push(Each),

				None => {},
			}
		}
	}

	match ToAdd.is_empty() && ToRemove.is_empty() {
		true => {},

		false => {
			crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::Fn::Fn(
				ToAdd,

				ToRemove,

				Environment.KnownLanguageIds(),
			);
		},
	}

	match Applied::Const.lock() {
		Ok(mut Guard) => {
			*Guard = Some(New);
		},

		Err(_) => {},
	}
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Delta::Applied;
use crate::ExtensionManagement::Enablement::Delta::Extension_Value;
use crate::ExtensionManagement::Enablement::Delta::Remember;
use crate::ExtensionManagement::Enablement::Query::Disabled;
