//! # LibraryMountain::Environment::ConfigurationProvider::GetValue: cache read
//!
//! ## Contract
//!
//! - `GetConfigurationValue(<Environment>, <Section>, <Overrides>) ->
//!   Result<Value, Error_Common::Enum>`: reads the shared
//!   `Loading::EffectiveConfigurationForRead` result (merged defaults + user +
//!   workspace + single-folder layer, overlaid with the workspaceFolder layer
//!   selected by `Overrides.Resource`, then the in-memory `Memory` layer), then
//!   walks nested keys; `None` returns the whole effective object,
//!   `Some("a.b.c")` walks nested keys.
//! - `MUST` overlay `[<language>]` and multi-identifier `[a][b]` block values
//!   when `OverrideIdentifier` is set; language-scoped values take precedence
//!   over base values and merge recursively when both sides are objects.
//! - `MUST` select the folder scope from `Overrides.Resource`: the containing
//!   folder's `.vscode/settings.json` when the resource lies inside an open
//!   folder, every open folder in index order when no resource is given, and no
//!   folder layer for a resource outside every open folder.
//! - Missing intermediate or leaf keys yield `Value::Null` and log a warning
//!   (mechanism: `match` returning `Ok(Value::Null)`), not an error.
//!
//! ## Limits
//!
//! - The base cache includes folder layers only for a single-folder workspace
//!   (where `.vscode/settings.json` is the workspace settings file). In a
//!   multi-root workspace the base is defaults + user + workspace and the
//!   folder layer is applied per read, so a resource outside every open folder
//!   sees no folder scope and a resource inside one folder sees only that
//!   folder's layer.
//! - Freshness of the folder layer depends on the 250 ms settings parse cache;
//!   freshness of the base tree depends on `Loading`.
//! - A `Memory`-target override is applied after the workspaceFolder layer, so
//!   it wins over a folder setting for the same key.
//! - A language block only overrides keys present at the requested section;
//!   absent language values fall back to the base value.

use Common::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common as Error_Common,
};
use serde_json::Value;

use crate::dev_log;

/// Looks `Path` up as a dot-separated path in `Node`.
fn LookupDotted<'a>(Node:&'a Value, Path:&str) -> Option<&'a Value> {
	Path.split('.').try_fold(Node, |Current, Key| Current.get(Key))
}

/// Retrieves a configuration value from the cached, merged configuration.
/// When `overrides.OverrideIdentifier` is set, language-scoped values
/// from `[<language>]` blocks in settings.json take precedence over base
/// values. Missing keys yield `Value::Null` and log a warning.
pub(super) async fn GetConfigurationValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	section:Option<String>,

	overrides:Overrides::Struct,
) -> Result<Value, Error_Common::Enum> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Getting configuration for section: {:?} \
		 (language: {:?})",
		section,
		overrides.OverrideIdentifier
	);

	// Shared read helper: base cache + workspaceFolder layer for this
	// resource + the in-memory `Memory` layer (which wins over disk scopes).
	let effective_root = super::Loading::EffectiveConfigurationForRead(
		Environment,
		overrides.Resource.as_ref(),
	)
	.await?;

	// Base value from the effective merged configuration. A missing base key
	// yields `Null` here and may still be supplied by a `[<language>]` block
	// below (a language override written without a base value must round-trip).
	let base_value = match section.as_deref() {
		None => effective_root.clone(),

		Some(section_path) => {
			LookupDotted(&effective_root, section_path)
				.cloned()
				.unwrap_or(Value::Null)
		},
	};

	// If a language override is requested, collect every `[<language>]` or
	// `[a][b]` block in the effective config naming the identifier and overlay
	// matching values on top of the base value. VS Code uses `[rust]`,
	// `[typescript]`, `[typescript][javascript]`, etc. as top-level keys.
	let configuration_value = match overrides.OverrideIdentifier {
		Some(ref lang_id) => {
			let language_layer = super::Loading::LanguageLayerFor(
				&effective_root,
				lang_id.as_str(),
			);

			match section.as_deref() {
				None => {
					// Return the whole merged config with every matching
					// language block deep-merged on top.
					let mut merged = base_value;

					if let Some(base_map) = merged.as_object_mut() {
						super::Loading::MergeSettingsTrees(
							base_map,
							&language_layer,
						);
					}

					merged
				},

				Some(section_path) => {
					let lang_root = Value::Object(language_layer);

					match LookupDotted(&lang_root, section_path) {
						Some(lang_value) => {
							let mut merged = base_value;

							super::Loading::MergeValues(
								&mut merged,
								lang_value.clone(),
							);

							merged
						},

						None => base_value,
					}
				},
			}
		},

		None => base_value,
	};

	// Validate that the configuration value exists
	if configuration_value.is_null() {
		dev_log!(
			"config",
			"warn: [ConfigurationProvider] Configuration section not found: \
			 {:?}",
			section
		);
	}

	Ok(configuration_value)
}
