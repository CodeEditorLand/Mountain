//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::UpdateMemoryConfiguration: applies a `Memory` target update and releases the state lock before the async caller re-merges configuration

/// Applies a `Memory` target update and releases the state lock before the
/// async caller re-merges configuration.
///
/// Default mode only: synchronous locked read-modify-write. Under
/// `ReactorConfiguration` this is the `async fn` below, which awaits the
/// memory scope actor's replace reply.
#[cfg(not(feature = "ReactorConfiguration"))]
pub(crate) fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	key: &str,

	value: &Value,

	scope_to_language: Option<bool>,

	LanguageOverride: &mut Option<String>,
) {
	let mut Guard =
		Environment.ApplicationState.Configuration.MemoryConfiguration.lock();

	let mut Root = match &*Guard {
		Value::Object(Object) => NormalizeSettingsTree(Object),

		_ => Map::new(),
	};

	let Requested = LanguageOverride.clone();

	let Existing = Requested
		.as_deref()
		.is_some_and(|LangID| HasLanguageOverride(&Root, LangID, key));

	*LanguageOverride =
		SelectLanguage(scope_to_language, Requested.as_deref(), Existing);

	Apply(&mut Root, key, value.clone(), LanguageOverride.as_deref());

	*Guard = Value::Object(Root);
}

/// Applies a `Memory` target update and awaits the memory scope actor's
/// replace reply before the async caller re-merges configuration.
///
/// # Reactor mode
///
/// Under `ReactorConfiguration` this is an `async fn`: it reads the latest
/// memory snapshot, normalizes it, resolves the language target through the
/// runtime, applies the settings write to the clone, then awaits a typed
/// `Replace` command on the memory scope's own reactor. The default mode
/// signature is the synchronous locked version.
#[cfg(feature = "ReactorConfiguration")]
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	key: &str,

	value: &Value,

	scope_to_language: Option<bool>,

	LanguageOverride: &mut Option<String>,
) {
	Environment
		.ApplicationState
		.Configuration
		.MemoryConfiguration
		.Update(|Current| {
			let mut Root = match Current {
				Value::Object(Object) => NormalizeSettingsTree(Object),

				_ => Map::new(),
			};

			let Requested = LanguageOverride.clone();

			let Existing = Requested
				.as_deref()
				.is_some_and(|LangID| HasLanguageOverride(&Root, LangID, key));

			*LanguageOverride = SelectLanguage(
				scope_to_language,
				Requested.as_deref(),
				Existing,
			);

			Apply(&mut Root, key, value.clone(), LanguageOverride.as_deref());

			Value::Object(Root)
		})
		.await;
}

use serde_json::{Map, Value};

use super::super::{
	Loading::NormalizeSettingsTree,
	Runtime::Update::{Apply, HasLanguageOverride, SelectLanguage},
};
