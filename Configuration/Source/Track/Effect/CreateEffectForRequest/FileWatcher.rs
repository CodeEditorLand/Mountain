//! # CreateEffectForRequest::FileWatcher: the file-watcher methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `FileWatcher.Watch`, `Unwatch`,
//!   `WatchStatus`, `Register`, `Unregister` and the MainThread
//!   `FileSystemEventService` methods `watch` and `unwatch`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for every method `Matches` accepts.
//! - `Register` MUST accept a string or number handle, a recursive flag
//!   defaulting true and a non-empty pattern filter; `Unregister` MUST accept
//!   the same handle shapes.
//! - `Watch` MUST accept `[root, options?]` where `options` is a boolean
//!   recursive flag or `{ recursive?, pattern?, excludes?, ignoreCreateEvents?,
//!   ignoreChangeEvents?, ignoreDeleteEvents?, filter? }`; it allocates a
//!   process-unique `watch-<n>` handle and registers it through
//!   `MountainEnvironment::RegisterFilteredWatcher` (which delegates to
//!   `Common::FileSystem::Watcher::Trait` and records the per-handle ignore
//!   flags), returning the handle string.
//! - `Register`, `Watch` and `watch` MUST carry the `ignoreCreateEvents` /
//!   `ignoreChangeEvents` / `ignoreDeleteEvents` flags from the options
//!   object, and `watch` MUST also map the correlated `filter` bitmask
//!   (`FileChangeFilter`: UPDATED=2, ADDED=4, DELETED=8) to those flags so
//!   the provider honors them when emitting events.
//! - `Unwatch` is the handle-taking alias of `Unregister`.
//! - `WatchStatus` MUST report live watcher state from
//!   `Environment::FileWatcherProvider::WatcherState`: for a handle `{ handle,
//!   active, aliasOf }`, otherwise `{ count, primaries, aliases }`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `WatchStatus` reports the provider registry, so watchers registered by
//!   `Register`, `Watch` and Wind's `file:watch` are all counted; it cannot
//!   report an OS-level failure that happened after registration.
//! - For `file:`/bare paths, `watch` registers under the session-stable handle
//!   `fs-event-<session>` and `unwatch` removes the same handle; both delegate
//!   to `Common::FileSystem::Watcher::Trait`. Provider schemes go through the
//!   `Bridge::Watch`/`Bridge::Unwatch` table instead (see the provider-scheme
//!   contract above).
//! - The vanilla extension host filters `ignore*Events` locally and does not
//!   transmit them through uncorrelated `$watch`; Mountain carries them when a
//!   caller supplies the flags explicitly (legacy `Watch`/`Register`, a
//!   workbench registration) or supplies the correlated `filter` mask.
//! - `Watch` does not emit its own `sky://` event: the provider's forwarder
//!   already emits `sky://vfs/fileChange` and `$fileWatcher:event` to Cocoon
//!   for every registered watcher (the Cocoon payload is the vanilla
//!   `{ created, changed, deleted, session? }` shape).
//! - `Watch` allocates handles from its own counter (`watch-<n>`) so they can
//!   never collide with Wind's numeric `file:watch` handles.
//! - `watch`/`unwatch` register local `FileWatcherProvider` watchers for
//!   `file:` URIs and bare paths. A provider scheme (`vscode-vfs:`, `memfs:`,
//!   ...) is looked up with `Environment::FileSystemProvider::Registry::Lookup`
//!   and forwarded through `Bridge::Watch` / `Bridge::Unwatch` (`fs.watch` /
//!   `fs.unwatch` -> `ExtHostFileSystem.$watch` / `$unwatch`) instead of
//!   touching local disk. The ext-host session is a random `f64`, while
//!   `Bridge::Watch` takes a `u64`: each ext-host session is mapped to a
//!   monotonic numeric session and remembered in a session -> provider-watch
//!   table so `unwatch` can address the same provider session. An unregistered
//!   provider scheme is refused with `Err(String)`.
//! - `EmitProviderFileEvents(Handle, Changes)` fans a provider change batch
//!   (`MainThreadFileSystemShape.$onFileSystemChange`) to every correlated
//!   provider watch on that handle as `$onFileEvent` with the original
//!   ext-host session, so `ExtHostFileSystemEventService` watchers on provider
//!   schemes fire; uncorrelated provider watches surface through the existing
//!   `sky://vfs/fileChange` provider-change emit.

/// Returns `true` when `MethodName` is one of the five file-watcher methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("FileWatcher").contains(&MethodName)
}

use std::sync::{
	Arc, Mutex, OnceLock,
	atomic::{AtomicU64, Ordering},
};

use Common::{Environment::Requires::Trait as _, FileSystem::Watcher};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Environment::{
		FileSystemProvider::{Bridge, Registry},
		FileWatcherProvider::{WatchFilter, WatcherState},
	},
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			BoolAtTrue,
			StringAt,
			StripFileURI,
		},
		MappedEffectType::MappedEffect,
	},
};

/// Monotonic handle counter for `FileWatcher.Watch` registrations. Prefixed
/// with `watch-` so a generated handle never collides with Wind's numeric
/// `file:watch` handles in the shared provider registry.
static NextWatchHandle:AtomicU64 = AtomicU64::new(1);

/// Monotonic numeric session handed to `Bridge::Watch`. The ext-host session
/// is a random `f64`, so this counter is the stable `u64` mapping the bridge
/// needs; the ext-host session itself is kept for `$onFileEvent`.
static NextProviderWatchSession:AtomicU64 = AtomicU64::new(1);

/// One provider-scheme watch started through the ext host's `$watch`.
#[derive(Clone)]
struct ProviderWatch {
	/// Ext-host session (random `f64`) used for `$onFileEvent` delivery.
	Session:f64,

	/// Stable numeric session handed to `Bridge::Watch` / `Bridge::Unwatch`.
	NumericSession:u64,

	/// Provider handle the change events arrive under.
	Handle:u32,

	/// Registered provider scheme.
	Scheme:String,

	/// Whether the ext host asked for correlated events (`$onFileEvent`).
	Correlated:bool,

	/// Root URI text of the watch for change filtering.
	RootURI:String,
}

/// Ext-host session -> provider watch entry, keyed by the `f64` bit pattern so
/// distinct random sessions never collide textually.
static ProviderWatches:OnceLock<Mutex<std::collections::HashMap<String, ProviderWatch>>> =
	OnceLock::new();

/// Returns the session-keyed provider watch table.
fn ProviderWatchMap() -> &'static Mutex<std::collections::HashMap<String, ProviderWatch>> {
	ProviderWatches.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Canonical map key for one ext-host session (`f64` bit pattern).
fn SessionKey(Session:f64) -> String {
	format!("{:016x}", Session.to_bits())
}

/// Extracts a URI string from a watch resource (bare string or
/// `UriComponents`), reconstructing `scheme://authority/path` when the
/// ext-host object carries no `external` field.
fn WatchResourceURI(Resource:&Value) -> String {
	match Resource {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object
				.get("external")
				.or_else(|| Object.get("value"))
				.and_then(Value::as_str)
			{
				if !Text.is_empty() {
					return Text.to_string();
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("");

			let Path =
				Object.get("path").and_then(Value::as_str).unwrap_or("");

			if !Scheme.is_empty() {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				return format!("{}://{}{}", Scheme, Authority, Path);
			}

			Path.to_string()
		},

		_ => String::new(),
	}
}

/// Extracts the path component of a URI string (or returns the text itself
/// when it carries no `scheme://authority`).
fn PathOfURI(Text:&str) -> String {
	match Text.find("://") {
		Some(Index) => {
			let AfterAuthority = &Text[Index + 3..];

			match AfterAuthority.find('/') {
				Some(Slash) => AfterAuthority[Slash..].to_string(),

				None => "/".to_string(),
			}
		},

		None => Text.to_string(),
	}
}

/// Whether `Change` is the watch root or below it.
fn ChangeWithinRoot(Root:&str, Change:&str) -> bool {
	let Root = Root.trim_end_matches('/');

	let Change = Change.trim_end_matches('/');

	if Root.is_empty() {
		return true;
	}

	Change == Root || Change.starts_with(&format!("{}/", Root))
}

/// Fans one provider change batch to the ext host's correlated provider
/// watchers via `$onFileEvent`.
///
/// `Handle` is the provider handle from `$onFileSystemChange`; `Changes` is the
/// `IFileChangeDto[]` array (`type`: 0 updated, 1 added, 2 deleted). Each
/// correlated watch on the handle receives the original ext-host `session` so
/// `ExtHostFileSystemEventService` matches it. Uncategorized/unknown change
/// types are reported as changes.
pub(crate) async fn EmitProviderFileEvents(Handle:u32, Changes:&Value) {
	let Some(Items) = Changes.as_array() else {
		return;
	};

	let mut Created:Vec<String> = Vec::new();

	let mut Changed:Vec<String> = Vec::new();

	let mut Deleted:Vec<String> = Vec::new();

	for Change in Items {
		let Kind = Change.get("type").and_then(Value::as_u64).unwrap_or(0);

		let Resource =
			Change.get("resource").cloned().unwrap_or(Value::Null);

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

	let Watches:Vec<ProviderWatch> = match ProviderWatchMap().lock() {
		Ok(Guard) => Guard
			.values()
			.filter(|Watch| Watch.Handle == Handle && Watch.Correlated)
			.cloned()
			.collect(),

		Err(_) => return,
	};

	for Watch in Watches {
		let Root = PathOfURI(&Watch.RootURI);

		let Within = |Items:&Vec<String>| -> Vec<String> {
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

		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$onFileEvent".to_string(),
			json!({
				"changed": Changed,
				"created": Created,
				"deleted": Deleted,
				"session": Watch.Session,
			}),
		)
		.await;
	}
}

/// Reads a handle-shaped value (string or number) into its string form.
fn HandleOf(Value:&Value) -> String {
	match Value {
		Value::String(S) => S.clone(),

		Value::Number(N) => N.to_string(),

		_ => String::new(),
	}
}

/// Reads a URI-shaped parameter (bare string or `UriComponents` object) into
/// its string form.
fn ResourceOf(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Parses the options for `FileWatcher.Watch` into `(recursive, pattern)`.
fn WatchOptions(Parameters:&Value) -> (bool, Option<String>) {
	match Parameters.get(1) {
		Some(Value::Bool(Flag)) => (*Flag, None),

		Some(Value::String(Pattern)) => {
			let Pattern = Pattern.trim();

			if Pattern.is_empty() {
				(true, None)
			} else {
				(true, Some(Pattern.to_string()))
			}
		},

		Some(Value::Object(Map)) => {
			let Recursive =
				Map.get("recursive").and_then(Value::as_bool).unwrap_or(true);

			let Pattern = Map
				.get("pattern")
				.and_then(Value::as_str)
				.map(str::trim)
				.filter(|P| !P.is_empty())
				.map(str::to_string);

			let Pattern = Pattern.or_else(|| {
				// The provider compiles `{a,b}` into an alternation, so
				// `excludes` is folded into that form rather than joined
				// with `|` (which the compiler escapes as a literal).
				let Globs:Vec<&str> = Map
					.get("excludes")
					.and_then(Value::as_array)
					.map(|Array| {
						Array.iter().filter_map(Value::as_str).collect()
					})
					.unwrap_or_default();

				if Globs.is_empty() {
					None
				} else {
					Some(format!("{{{}}}", Globs.join(",")))
				}
			});

			(Recursive, Pattern)
		},

		_ => (true, None),
	}
}

/// Reads per-kind ignore flags from a watch options object. Accepts the
/// ext-host camelCase flags and the correlated `filter` bitmask
/// (`FileChangeFilter`: UPDATED=2, ADDED=4, DELETED=8). Absent flags mean
/// "honor every kind".
fn WatchFilterOf(Options:&Value) -> WatchFilter {
	let mut Filter = WatchFilter::default();

	let Some(Map) = Options.as_object() else {
		return Filter;
	};

	if Map
		.get("ignoreCreateEvents")
		.and_then(Value::as_bool)
		.unwrap_or(false)
	{
		Filter.IgnoreCreate = true;
	}

	if Map
		.get("ignoreChangeEvents")
		.and_then(Value::as_bool)
		.unwrap_or(false)
	{
		Filter.IgnoreChange = true;
	}

	if Map
		.get("ignoreDeleteEvents")
		.and_then(Value::as_bool)
		.unwrap_or(false)
	{
		Filter.IgnoreDelete = true;
	}

	if let Some(Mask) = Map.get("filter").and_then(Value::as_u64) {
		Filter.IgnoreChange = Filter.IgnoreChange || (Mask & 2) == 0;

		Filter.IgnoreCreate = Filter.IgnoreCreate || (Mask & 4) == 0;

		Filter.IgnoreDelete = Filter.IgnoreDelete || (Mask & 8) == 0;
	}

	Filter
}

/// Reads the live watcher registry into primary and alias handle lists.
fn WatchRegistrySnapshot(
	run_time:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,
) -> (Vec<String>, Vec<(String, String)>) {
	let State = WatcherState::Get(run_time.Environment.as_ref());

	let Primaries:Vec<String> = State
		.Entries
		.lock()
		.ok()
		.map(|Guard| Guard.iter().map(|(Handle, _)| Handle.clone()).collect())
		.unwrap_or_default();

	let Aliases:Vec<(String, String)> = State
		.HandleToPrimary
		.lock()
		.ok()
		.map(|Guard| {
			Guard
				.iter()
				.map(|(Handle, Primary)| (Handle.clone(), Primary.clone()))
				.collect()
		})
		.unwrap_or_default();

	(Primaries, Aliases)
}

/// Builds the file-watcher effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `RegisterWatcher` or `UnregisterWatcher` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"FileWatcher.Watch" => {
			effect!(run_time, {
				let Root = StringAt(&Parameters, 0);

				if Root.is_empty() {
					return Err(
						"FileWatcher.Watch: missing root path".to_string()
					);
				}

				let (IsRecursive, Pattern) = WatchOptions(&Parameters);

				let Options =
					Parameters.get(1).cloned().unwrap_or(Value::Null);

				let Filter = WatchFilterOf(&Options);

				let Handle = format!(
					"watch-{}",
					NextWatchHandle.fetch_add(1, Ordering::Relaxed)
				);

				M!(run_time
					.Environment
					.RegisterFilteredWatcher(
						Handle.clone(),

						std::path::PathBuf::from(Root),

						IsRecursive,

						Pattern,

						Filter,
					)
					.await
					.map(|_| json!(Handle))
					|> Text)
			})
		},

		"FileWatcher.Unwatch" => {
			effect!(run_time, {
				let provider:Arc<dyn Watcher::Trait> =
					run_time.Environment.Require();

				let Handle =
					Parameters.get(0).map(HandleOf).unwrap_or_default();

				if Handle.is_empty() {
					return Err(
						"FileWatcher.Unwatch: missing handle".to_string()
					);
				}

				M!(provider
					.UnregisterWatcher(Handle)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileWatcher.WatchStatus" => {
			effect!(run_time, {
				let (Primaries, Aliases) = WatchRegistrySnapshot(&run_time);

				let Handle =
					Parameters.get(0).map(HandleOf).unwrap_or_default();

				if Handle.is_empty() {
					return Ok(json!({
						"aliases": Aliases.iter().map(|(Alias, Primary)| {
							json!({ "handle": Alias, "primary": Primary })
						}).collect::<Vec<_>>(),
						"count": Primaries.len() + Aliases.len(),
						"primaries": Primaries,
					}));
				}

				let AliasOf = Aliases
					.iter()
					.find(|(Alias, _)| Alias == &Handle)
					.map(|(_, Primary)| Primary.clone());

				let Active = Primaries.iter().any(|Primary| Primary == &Handle)
					|| AliasOf.is_some();

				Ok(json!({
					"active": Active,
					"aliasOf": AliasOf,
					"handle": Handle,
				}))
			})
		},

		"FileWatcher.Register" => {
			effect!(run_time, {
				// Cocoon's `NextProviderHandle()` returns a number;
				// older callers pass a string. Accept both shapes
				// rather than silently collapsing numbers to "".
				let Handle =
					Parameters.get(0).map(HandleOf).unwrap_or_default();

				let Root = StringAt(&Parameters, 1);

				let IsRecursive = BoolAtTrue(&Parameters, 2);

				let Pattern = Parameters
					.get(3)
					.and_then(Value::as_str)
					.map(str::to_string)
					.filter(|Pat| !Pat.is_empty());

				let Options =
					Parameters.get(4).cloned().unwrap_or(Value::Null);

				let Filter = WatchFilterOf(&Options);

				M!(run_time
					.Environment
					.RegisterFilteredWatcher(
						Handle,

						std::path::PathBuf::from(Root),

						IsRecursive,

						Pattern,

						Filter,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"FileWatcher.Unregister" => {
			effect!(run_time, {
				let provider:Arc<dyn Watcher::Trait> =
					run_time.Environment.Require();

				let Handle =
					Parameters.get(0).map(HandleOf).unwrap_or_default();

				M!(provider
					.UnregisterWatcher(Handle)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadFileSystemEventServiceShape.$watch(extensionId, session,
		// resource, opts, correlate): the extension host asks the main thread
		// to watch a resource on its behalf. A provider scheme goes through
		// the extension host's own provider watcher (`Bridge::Watch`); `file:`
		// and bare paths stay on the local `FileWatcherProvider`.
		"watch" => {
			effect!(run_time, {
				let SessionText =
					Parameters.get(1).map(HandleOf).unwrap_or_default();

				let Resource =
					Parameters.get(2).cloned().unwrap_or(Value::Null);

				let Options =
					Parameters.get(3).cloned().unwrap_or_else(|| json!({}));

				let Correlated =
					Parameters.get(4).and_then(Value::as_bool).unwrap_or(false);

				let URI = WatchResourceURI(&Resource);

				if let Some(Scheme) = Registry::SchemeOf(&URI) {
					let Registration =
						Registry::Lookup(&Scheme).ok_or_else(|| {
							format!(
								"watch: {}",
								Registry::UnsupportedSchemeMessage(&Scheme)
							)
						})?;

					let Session = SessionText
						.parse::<f64>()
						.ok()
						.filter(|Value| Value.is_finite())
						.ok_or_else(|| {
							format!(
								"watch: invalid session '{}' for provider \
								 scheme '{}'",
								SessionText, Scheme
							)
						})?;

					let Key = SessionKey(Session);

					let Previous = ProviderWatchMap()
						.lock()
						.ok()
						.and_then(|mut Guard| Guard.remove(&Key));

					if let Some(Previous) = Previous {
						if let Some(OldRegistration) =
							Registry::Lookup(&Previous.Scheme)
						{
							let _ = Bridge::Unwatch(
								&OldRegistration,
								Previous.NumericSession,
							)
							.await;
						}
					}

					let NumericSession = NextProviderWatchSession
						.fetch_add(1, Ordering::Relaxed);

					Bridge::Watch(
						&Registration,
						Registry::Components(&URI),
						NumericSession,
						Options,
					)
					.await
					.map_err(|Message| format!("watch: {}", Message))?;

					if let Ok(mut Guard) = ProviderWatchMap().lock() {
						Guard.insert(
							Key,
							ProviderWatch {
								Correlated,
								Handle:Registration.Handle as u32,
								NumericSession,
								RootURI:URI,
								Scheme,
								Session,
							},
						);
					}

					return Ok(json!(null));
				}

				let Root = StripFileURI(&ResourceOf(&Resource));

				let IsRecursive = Options
					.get("recursive")
					.and_then(Value::as_bool)
					.unwrap_or(true);

				let Pattern = Options
					.get("excludes")
					.and_then(Value::as_array)
					.map(|Excludes| {
						Excludes
							.iter()
							.filter_map(Value::as_str)
							.map(str::to_string)
							.collect::<Vec<_>>()
					})
					.filter(|Excludes| !Excludes.is_empty())
					.map(|Excludes| format!("{{{}}}", Excludes.join(",")));

				let Filter = WatchFilterOf(&Options);

				let Handle = format!("fs-event-{}", SessionText);

				M!(run_time
					.Environment
					.RegisterFilteredWatcher(
						Handle,

						Root,

						IsRecursive,

						Pattern,

						Filter,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadFileSystemEventServiceShape.$unwatch(session).
		"unwatch" => {
			effect!(run_time, {
				let SessionText =
					Parameters.get(0).map(HandleOf).unwrap_or_default();

				let Session = SessionText
					.parse::<f64>()
					.ok()
					.filter(|Value| Value.is_finite());

				if let Some(Session) = Session {
					let Watch = ProviderWatchMap()
						.lock()
						.ok()
						.and_then(|mut Guard| {
							Guard.remove(&SessionKey(Session))
						});

					if let Some(Watch) = Watch {
						if let Some(Registration) =
							Registry::Lookup(&Watch.Scheme)
						{
							Bridge::Unwatch(
								&Registration,
								Watch.NumericSession,
							)
							.await
							.map_err(|Message| {
								format!("unwatch: {}", Message)
							})?;
						}

						return Ok(json!(null));
					}
				}

				let provider:Arc<dyn Watcher::Trait> =
					run_time.Environment.Require();

				M!(provider
					.UnregisterWatcher(format!("fs-event-{}", SessionText))
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}
