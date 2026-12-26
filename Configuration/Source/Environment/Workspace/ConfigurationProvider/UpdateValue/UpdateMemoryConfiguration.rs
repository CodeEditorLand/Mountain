//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::UpdateMemoryConfiguration: fn

/// Applies a `Memory` target update and releases the state lock before the
/// async caller re-merges configuration.
///
/// Default mode only: synchronous locked read-modify-write. Under
/// `ReactorConfiguration` this is the `async fn` below, which awaits the
/// memory scope actor's replace reply.
#[cfg(not(feature = "ReactorConfiguration"))]
pub(crate) fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:&str,

	value:&Value,

	scope_to_language:Option<bool>,

	LanguageOverride:&mut Option<String>,
) {

	let mut Guard =
		Environment.ApplicationState.Configuration.MemoryConfiguration.lock();

	let mut Root = match &*Guard {
		Value::Object(Object) => {
			super::super::Loading::NormalizeSettingsTree(Object)
		},

		_ => Map::new(),
	};

	// `scopeToLanguage: undefined` falls back to the base key when the memory
	// layer has no existing language override for this key.
	if scope_to_language.is_none() {
		if let Some(LangID) = LanguageOverride.as_deref() {
			if !super::super::Loading::HasLanguageOverride(&Root, LangID, key) {
				*LanguageOverride = None;
			}
		}
	}

	super::super::Loading::ApplySettingsWrite(
		&mut Root,

		key,

		value.clone(),

		LanguageOverride.as_deref(),
	);

	*Guard = Value::Object(Root);
}

/// Applies a `Memory` target update and awaits the memory scope actor's
/// replace reply before the async caller re-merges configuration.
///
/// # Reactor mode
///
/// Under `ReactorConfiguration` this is an `async fn`: it reads the latest
/// memory snapshot, normalizes it, adjusts `LanguageOverride` with the same
/// rules, applies the settings write to the clone, then awaits a typed
/// `Replace` command on the memory scope's own reactor. The default mode
/// signature is the synchronous locked version.
#[cfg(feature = "ReactorConfiguration")]
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:&str,

	value:&Value,

	scope_to_language:Option<bool>,

	LanguageOverride:&mut Option<String>,
) {

	Environment
		.ApplicationState
		.Configuration
		.MemoryConfiguration
		.Update(|Current| {
			let mut Root = match Current {
				Value::Object(Object) => {
					super::super::Loading::NormalizeSettingsTree(Object)
				},

				_ => Map::new(),
			};

			// `scopeToLanguage: undefined` falls back to the base key when
			// the memory layer has no existing language override for this
			// key.
			if scope_to_language.is_none() {
				if let Some(LangID) = LanguageOverride.as_deref() {
					if !super::super::Loading::HasLanguageOverride(
						&Root, LangID, key,
					) {
						*LanguageOverride = None;
					}
				}
			}

			super::super::Loading::ApplySettingsWrite(
				&mut Root,

				key,

				value.clone(),

				LanguageOverride.as_deref(),
			);

			Value::Object(Root)
		})
		.await;
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Configuration::DTO::{Overrides, Target},
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		ReadFile::Fn as ReadFile,
		WriteFileBytes::Fn as WriteFileBytes,
	},
	IPC::SkyEvent,
};

use serde_json::{Map, Value, json};

use tauri::Manager;

use crate::{
	Environment::Utility,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
