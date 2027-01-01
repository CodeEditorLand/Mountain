//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Envelope::Overlay_Metadata::Fn: Overlay_Metadata

/// Overlays the stored extension metadata (`pinned`, `preRelease`,
/// `publisherId`, `uuid`, ...) onto each `ILocalExtension` of a
/// `getInstalled` response, keyed by the envelope's `identifier.id`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	Response:Value,
) -> Value {

	match Response {
		Value::Array(Entries) => {
			Value::Array(
				Entries
					.into_iter()
					.map(|mut Entry| {
						if let Some(ID) =
							super::super::Identity::ID_From_Value::Fn(&Entry)

						{
							if let Some(Value::Object(Stored)) =
								ExtensionMetadata::Get::Fn(&ID.to_lowercase())

							{
								if let Value::Object(ref mut Fields) = Entry {
									for (Key, Override) in Stored {
										Fields.insert(Key, Override);
									}
								}
							}
						}

						Entry
					})
					.collect(),
			)
		},

		Other => Other,
	}
}

use std::sync::Arc;

use Common::ExtensionManagement::ContractExtensionManagement as _;

use serde_json::{Value, json};

use crate::{
	ApplicationState::State::FeatureState::ExtensionMetadata,
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Extension::{
				ExtensionGetManifest,
				ExtensionInstall,
				ExtensionUninstall,
			},
			Extensions::{
				ExtensionsGet::Fn as ExtensionsGet,
				ExtensionsGetAll::Fn as ExtensionsGetAll,
				ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
				ExtensionsIsActive::Fn as ExtensionsIsActive,
			},
		},
		Shared::Utilities::{
			Path::PathExtraction,
			Wire::JSONValueHelpers::ArgString::Fn as ArgString,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
