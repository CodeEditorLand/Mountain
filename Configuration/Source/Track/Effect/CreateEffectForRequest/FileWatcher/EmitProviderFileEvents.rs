//! # CreateEffectForRequest::FileWatcher::EmitProviderFileEvents: provider change fan-out
//!
//! ## Contract
//!
//! - `Fn(Handle:u32, Changes:&Value)`: fans one provider change batch
//!   (`MainThreadFileSystemShape.$onFileSystemChange`) to every correlated
//!   provider watch on that handle as `$onFileEvent` with the original ext-host
//!   session.
//!
//! ## Limits
//!
//! - Uncategorized/unknown change types are reported as changes.

/// Fans one provider change batch to the ext host's correlated provider
/// watchers via `$onFileEvent`.
///
/// `Handle` is the provider handle from `$onFileSystemChange`; `Changes` is the
/// `IFileChangeDTO[]` array (`type`: 0 updated, 1 added, 2 deleted). Each
/// correlated watch on the handle receives the original ext-host `session` so
/// `ExtHostFileSystemEventService` matches it. Uncategorized/unknown change
/// types are reported as changes.
pub(crate) async fn Fn(Handle: u32, Changes: &Value) {
	let Some(Items) = Changes.as_array() else {
		return;
	};

	let mut Created: Vec<String> = Vec::new();

	let mut Changed: Vec<String> = Vec::new();

	let mut Deleted: Vec<String> = Vec::new();

	for Change in Items {
		let Kind = Change.get("type").and_then(Value::as_u64).unwrap_or(0);

		let Resource = Change.get("resource").cloned().unwrap_or(Value::Null);

		let URI = WatchResourceURI(&Resource);

		if URI.is_empty() {
			continue;
		}

		match Kind {
			1 => Created.push(URI),

			2 => Deleted.push(URI),

			_ => Changed.push(URI),
		}
	}

	if Created.is_empty() && Changed.is_empty() && Deleted.is_empty() {
		return;
	}

	let Watches: Vec<ProviderWatch> = match ProviderWatchMap().lock() {
		Ok(Guard) => {
			Guard
				.values()
				.filter(|Watch| Watch.Handle == Handle && Watch.Correlated)
				.cloned()
				.collect()
		},

		Err(_) => return,
	};

	for Watch in Watches {
		let Root = PathOfURI(&Watch.RootURI);

		let Within = |Items: &Vec<String>| -> Vec<String> {
			Items
				.iter()
				.filter(|URI| ChangeWithinRoot(&Root, &PathOfURI(URI)))
				.cloned()
				.collect()
		};

		let Created = Within(&Created);

		let Changed = Within(&Changed);

		let Deleted = Within(&Deleted);

		if Created.is_empty() && Changed.is_empty() && Deleted.is_empty() {
			continue;
		}

		#[cfg(feature = "ReactorBestEffort")]
		{
			crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
				"cocoon-main",

				&("$onFileEvent".to_string()),

				json!({
				"changed": Changed,
				"created": Created,
				"deleted": Deleted,
				"session": Watch.Session,
				}),
			);
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$onFileEvent".to_string(),
				json!({
				"changed": Changed,
				"created": Created,
				"deleted": Deleted,
				"session": Watch.Session,
				}),
			)
			.await
			{
				Ok(()) => {},

				Err(Error) => {
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] Cocoon notification failed: {:?}",
						Error
					);
				},
			}
		}
	}
}

use serde_json::{Value, json};

use super::{
	Path::{
		ChangeWithinRoot::Fn as ChangeWithinRoot,
		PathOfURI::Fn as PathOfURI,
		WatchResourceURI::Fn as WatchResourceURI,
	},
	Provider::{
		ProviderWatch::ProviderProviderWatch as ProviderWatch,
		ProviderWatchMap::Fn as ProviderWatchMap,
	},
};
