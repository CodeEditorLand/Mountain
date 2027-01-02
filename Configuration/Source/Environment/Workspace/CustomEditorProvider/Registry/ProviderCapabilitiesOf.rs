//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::ProviderCapabilitiesOf: provider capability flags relevant to custom-editor navigation resolution

/// Provider capability flags relevant to custom-editor navigation resolution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegistryProviderCapabilitiesOf {
	/// Provider advertises `capabilities.supportsOutline`.
	pub SupportsOutline: bool,

	/// Provider advertises `capabilities.supportsNavigation`.
	pub SupportsNavigation: bool,
}

/// Reads the capability flags from stored provider options.
fn Flags(Options: &Value) -> RegistryProviderCapabilitiesOf {
	let Capabilities = match Options.get("capabilities") {
		Some(Nested) if Nested.is_object() => Nested,

		_ => Options,
	};

	let Flag = |Name: &str| {
		Capabilities.get(Name).and_then(Value::as_bool).unwrap_or(false)
	};

	RegistryProviderCapabilitiesOf {
		SupportsNavigation: Flag("supportsNavigation"),

		SupportsOutline: Flag("supportsOutline"),
	}
}

/// Returns the capability flags stored for a registered provider.
pub fn Fn(ViewType: &str) -> RegistryProviderCapabilitiesOf {
	let Options =
		GetCustomEditorProviderOptions(ViewType).unwrap_or(Value::Null);

	Flags(&Options)
}

#[cfg(test)]
mod Test {
	use serde_json::{Value, json};

	use super::{Flags, RegistryProviderCapabilitiesOf};

	#[test]
	fn Flags_Reads_Nested_And_Top_Level_Capabilities() {
		let Nested = Flags(&json!({
			"capabilities": {
				"supportsNavigation": true,
				"supportsOutline": true,
			},
			"supportsMultipleEditorsPerDocument": true,
		}));

		assert!(Nested.SupportsNavigation);

		assert!(Nested.SupportsOutline);

		let TopLevel = Flags(&json!({
			"supportsNavigation": true,
			"supportsOutline": false,
		}));

		assert!(TopLevel.SupportsNavigation);

		assert!(!TopLevel.SupportsOutline);

		let Missing = Flags(&json!({
			"capabilities": { "supportsOutline": "yes" },
		}));

		assert!(!Missing.SupportsNavigation);

		assert!(!Missing.SupportsOutline);

		assert_eq!(
			Flags(&Value::Null),
			RegistryProviderCapabilitiesOf::default()
		);
	}
}

use serde_json::Value;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Registry::GetCustomEditorProviderOptions::Fn as GetCustomEditorProviderOptions,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
