//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Parse::Identifiers_From_Args::Fn: Identifiers_From_Args

/// Every extension identifier an argument list names: bare strings, arrays,
/// identifier envelopes or an options object carrying `ids`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest) fn Fn(
	Arguments:&[Value],
) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Each in Arguments {
		match Each {
			Value::String(ID) => Out.push(ID.clone()),

			Value::Array(Items) => {
				for Item in Items {
					if let Some(ID) = super::Identifier_From_Value::Fn(Item) {
						Out.push(ID);
					}
				}
			},

			Value::Object(Options) => {
				match Options.get("ids").and_then(Value::as_array) {
					Some(Items) => {
						for Item in Items {
							if let Some(ID) =
								super::Identifier_From_Value::Fn(Item)

							{
								Out.push(ID);
							}
						}
					},

					None => {
						if let Some(ID) = super::Identifier_From_Value::Fn(Each)

						{
							Out.push(ID);
						}
					},
				}
			},

			_ => {},
		}
	}

	Out
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
