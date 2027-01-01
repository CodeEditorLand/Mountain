//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Position::PositionFrom::Fn: PositionFrom

/// Converts one `{line, character}` (0-based) or `{lineNumber, column}`
/// (1-based) value into the zero-based provider position DTO.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Value:&Value,
) -> Position::DTOPosition {

	let Line = Value
		.get("line")
		.or_else(|| Value.get("lineNumber"))
		.and_then(Value::as_u64)
		.unwrap_or(0);

	let Character = Value
		.get("character")
		.or_else(|| Value.get("column"))
		.and_then(Value::as_u64)
		.unwrap_or(0);

	let (LineNumber, Column) = match Value.get("line").is_none()

		&& Value.get("character").is_none()

		&& (Value.get("lineNumber").is_some() || Value.get("column").is_some())

	{
		true => {
			(Line.saturating_sub(1) as u32, Character.saturating_sub(1) as u32)
		},

		false => (Line as u32, Character as u32),
	};

	Position::DTOPosition { LineNumber, Column }
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::ContractRegistryTrait as _,
	},
};

use serde::Serialize;

use serde_json::{Value, json};

use url::Url;

use crate::{
	Environment::Language::LanguageFeatureProvider::{
		FeatureMethods::Dispatch::{Forward, Resolve, Wire},
		ProviderLookup::Lookup::ProvideRawValue::Fn as ProvideRawValue,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
