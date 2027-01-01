//! # CreateEffectForRequest::FileWatcher::CreateEffect: file-watcher effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for every method `Matches::Fn` accepts, or returns
//!   `None` for a method this module does not handle.
//! - `Register`, `Watch` and `watch` carry the `ignoreCreateEvents` /
//!   `ignoreChangeEvents` / `ignoreDeleteEvents` flags from the options object,
//!   and `watch` maps the correlated `filter` bitmask (`FileChangeFilter`:
//!   UPDATED=2, ADDED=4, DELETED=8) to those flags.
//!
//! ## Limits
//!
//! - `WatchStatus` reports the provider registry, not an OS-level failure.
//! - The vanilla extension host filters `ignore*Events` locally; Mountain
//!   carries them when a caller supplies the flags or the correlated `filter`
//!   mask.

/// Builds the file-watcher effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `RegisterWatcher` or `UnregisterWatcher` fails.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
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

				let Options = Parameters.get(1).cloned().unwrap_or(Value::Null);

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
				let provider: Arc<dyn Watcher::ContractWatcher> =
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

				let Options = Parameters.get(4).cloned().unwrap_or(Value::Null);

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
				let provider: Arc<dyn Watcher::ContractWatcher> =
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
		// the extension host's own provider watcher
		// (`Bridge::Watch::Watch::Fn`); `file:` and bare paths stay on the
		// local `FileWatcherProvider`.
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

				if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&URI) {
					// Built-in/virtual schemes such as `vscode:` (the JSON
					// language client watches `vscode://schemas/...`) have no
					// extension FileSystemProvider registered in Mountain.
					// VS Code's MainThreadFileSystemEventService logs a
					// warning and does not reject `$watch` for a scheme the
					// file service cannot handle; the watcher simply never
					// fires. Rejecting here surfaced as
					// `Relay:Remote:-32000:watch: No file system provider
					// registered for scheme 'vscode'` in the extension host
					// log, so treat an unregistered scheme as an accepted
					// no-op (and leave `unwatch` to the idempotent unknown
					// handle path below).
					let Registration =
						match Registry::Lookup::Lookup::Fn(&Scheme) {
							Some(Registration) => Registration,

							None => {
								crate::dev_log!(
								"filewatcher",

								"warn: [FileWatcher] watch skipped: {}",

								Registry::Lookup::UnsupportedSchemeMessage::Fn(
									&Scheme
								)
							);

								return Store::Foundation::Discard::Ack::Fn(
								Store::Foundation::Discard::Reason::DiscardReasonRow::New(
									"Effect:FileWatcher",
								),
							);
							},
						};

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
							Registry::Lookup::Lookup::Fn(&Previous.Scheme)
						{
							// swallow-policy: justified: unwatch of an already
							// removed registration is an expected failure
							let _ = Bridge::Watch::Unwatch::Fn(
								&OldRegistration,
								Previous.NumericSession,
							)
							.await;
						}
					}

					let NumericSession = NextProviderWatchSession
						.fetch_add(1, Ordering::Relaxed);

					M!((Bridge::Watch::Watch::Fn(
						&Registration,

						Registry::Components::Components::Fn(&URI),

						NumericSession,

						Options,
					)
					.await) |> Context("watch"))?;

					if let Ok(mut Guard) = ProviderWatchMap().lock() {
						Guard.insert(
							Key,
							ProviderWatch {
								Correlated,
								Handle: Registration.Handle as u32,
								NumericSession,
								RootURI: URI,
								Scheme,
								Session,
							},
						);
					}

					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:FileWatcher",
						),
					);
				}

				// `WatchResourceURI` already accepts bare strings and
				// `URIComponents` objects (including a `file:` scheme); the
				// provider-scheme branch above returned before this point, so
				// `StripFileURI` yields the local root path.
				let Root = StripFileURI(&WatchResourceURI(&Resource));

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
					let Watch =
						ProviderWatchMap().lock().ok().and_then(|mut Guard| {
							Guard.remove(&SessionKey(Session))
						});

					if let Some(Watch) = Watch {
						if let Some(Registration) =
							Registry::Lookup::Lookup::Fn(&Watch.Scheme)
						{
							M!((Bridge::Watch::Unwatch::Fn(
								&Registration,

								Watch.NumericSession,
							)
							.await) |> Context("unwatch"))?;
						}

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:FileWatcher",
							),
						);
					}
				}

				let provider: Arc<dyn Watcher::ContractWatcher> =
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

use std::sync::{Arc, atomic::Ordering};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	FileSystem::Watcher,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Environment::FileSystemProvider::{Bridge, Registry},
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Flag::BoolAtTrue::Fn as BoolAtTrue,
			Shape::StripFileURI::Fn as StripFileURI,
			Text::StringAt::Fn as StringAt,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
};
use super::{
	Handle::{
		HandleOf::Fn as HandleOf,
		NextWatchHandle::Static as NextWatchHandle,
	},
	Path::WatchResourceURI::Fn as WatchResourceURI,
	Provider::{
		NextProviderWatchSession::Static as NextProviderWatchSession,
		ProviderWatch::ProviderProviderWatch as ProviderWatch,
		ProviderWatchMap::Fn as ProviderWatchMap,
		SessionKey::Fn as SessionKey,
	},
	Watch::{
		WatchFilterOf::Fn as WatchFilterOf,
		WatchOptions::Fn as WatchOptions,
		WatchRegistrySnapshot::Fn as WatchRegistrySnapshot,
	},
};
