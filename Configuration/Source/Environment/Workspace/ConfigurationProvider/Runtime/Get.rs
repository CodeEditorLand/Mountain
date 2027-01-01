//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Get: scoped configuration reads

/// Reads a configuration value from `Root` with an optional dotted `Section`
/// and an optional `[<language>]` override.
///
/// A missing section yields `Value::Null`. When `Language` is set, every
/// matching `[<a>][<b>]` block in `Root` is merged on top of the base value
/// (multi-identifier blocks first, the single `[<language>]` block last);
/// language values win over base values and merge recursively when both sides
/// are objects.
pub(crate) fn Fn(
	Root: &Value,

	Section: Option<&str>,

	Language: Option<&str>,
) -> Value {
	let base_value = match Section {
		None => Root.clone(),

		Some(section_path) => {
			super::Lookup::Dotted(Root, section_path)
				.cloned()
				.unwrap_or(Value::Null)
		},
	};

	match Language {
		Some(lang_id) => {
			let language_layer =
				super::super::Loading::LanguageLayerFor(Root, lang_id);

			match Section {
				None => {
					let mut merged = base_value;

					if let Some(base_map) = merged.as_object_mut() {
						super::super::Loading::MergeSettingsTrees(
							base_map,
							&language_layer,
						);
					}

					merged
				},

				Some(section_path) => {
					let lang_root = Value::Object(language_layer);

					match super::Lookup::Dotted(&lang_root, section_path) {
						Some(lang_value) => {
							let mut merged = base_value;

							super::super::Loading::MergeValues(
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
	}
}

use serde_json::Value;
