//! # LibraryMountain::FileSystem::Struct::CreateTreeItemDTO: tree item builder

impl super::MountainFileSystem {

	/// Builds one VS Code-shaped tree item for a file or directory.
	pub(in crate::FileSystem) fn CreateTreeItemDTO(
		&self,

		Name:&str,

		URI:&Url,

		FileType:Type::ContractDTOEnum,
	) -> Value {
		json!({
			// 1 = collapsed, 0 = leaf.
			"collapsibleState": if FileType == Type::ContractDTOEnum::Directory { 1 } else { 0 },
			"command": if FileType == Type::ContractDTOEnum::File {
				Some(json!({
					"arguments": [json!({ "external": URI.to_string() })],
					"id": "vscode.open",
					"title": "Open File"
				}))
			} else {
				None
			},
			"handle": URI.to_string(),
			"label": { "label": Name },
			"resourceUri": json!({ "external": URI.to_string() })
		})
	}
}

use Common::FileSystem::DTO::Type;

use serde_json::{Value, json};

use url::Url;
