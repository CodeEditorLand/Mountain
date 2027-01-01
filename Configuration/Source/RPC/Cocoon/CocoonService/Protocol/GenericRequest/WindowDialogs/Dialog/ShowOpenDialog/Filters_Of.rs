//! # WindowDialogs::Dialog::ShowOpenDialog::Filters_Of: file-filter normaliser

/// Normalizes the ext-host `filters` map/array and the DTO `filterList` into
/// `FileFilter` entries.
pub(crate) fn Fn(Options: &Value) -> Option<Vec<FileFilter::DTOFileFilter>> {
	let Raw = Options.get("filters").or_else(|| Options.get("filterList"))?;

	let mut Filters: Vec<FileFilter::DTOFileFilter> = Vec::new();

	match Raw {
		Value::Object(Map) => {
			for (Name, Extensions) in Map {
				let ExtensionList: Vec<String> = Extensions
					.as_array()
					.map(|Entries| {
						Entries
							.iter()
							.filter_map(|Each| {
								Each.as_str().map(str::to_string)
							})
							.collect()
					})
					.unwrap_or_default();

				if !ExtensionList.is_empty() {
					Filters.push(FileFilter::DTOFileFilter {
						Name: Name.clone(),

						ExtensionList,
					});
				}
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				let Name = Item
					.get("name")
					.or_else(|| Item.get("Name"))
					.and_then(Value::as_str)
					.unwrap_or("Files")
					.to_string();

				let ExtensionList: Vec<String> = Item
					.get("extensions")
					.or_else(|| Item.get("extensionList"))
					.or_else(|| Item.get("Extensions"))
					.or_else(|| Item.get("ExtensionList"))
					.and_then(Value::as_array)
					.map(|Entries| {
						Entries
							.iter()
							.filter_map(|Each| {
								Each.as_str().map(str::to_string)
							})
							.collect()
					})
					.unwrap_or_default();

				if !ExtensionList.is_empty() {
					Filters.push(FileFilter::DTOFileFilter {
						Name,
						ExtensionList,
					});
				}
			}
		},

		_ => return None,
	}

	match Filters.is_empty() {
		true => None,

		false => Some(Filters),
	}
}

use serde_json::Value;
use Common::UserInterface::DTO::FileFilter;
