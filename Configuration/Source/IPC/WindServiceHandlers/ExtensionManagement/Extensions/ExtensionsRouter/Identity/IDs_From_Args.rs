//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter::Identity::IDs_From_Args::Fn: IDs_From_Args

/// Every extension identifier an argument list names: bare strings, `id`
/// fields or `identifier.id` envelopes (flat or inside one array).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsRouter) fn Fn(
	Arguments: &[Value],
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Each in Arguments {
		match Each {
			Value::String(ID) => Out.push(ID.clone()),

			Value::Array(Items) => {
				for Item in Items {
					match Item {
						Value::String(ID) => Out.push(ID.clone()),

						Other => {
							if let Some(ID) = super::ID_From_Value::Fn(Other) {
								Out.push(ID);
							}
						},
					}
				}
			},

			Other => {
				if let Some(ID) = super::ID_From_Value::Fn(Other) {
					Out.push(ID);
				}
			},
		}
	}

	Out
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
