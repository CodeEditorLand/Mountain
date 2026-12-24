//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Position::PositionFrom::Fn: PositionFrom
//!

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::Trait as _,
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
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

/// Converts one `{line, character}` (0-based) or `{lineNumber, column}`
/// (1-based) value into the zero-based provider position DTO.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(Value:&Value) -> Position::Struct {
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

	let OneBased = Value.get("line").is_none()
		&& Value.get("character").is_none()
		&& (Value.get("lineNumber").is_some() || Value.get("column").is_some());

	let (LineNumber, Column) = match OneBased {
		true => {
			(Line.saturating_sub(1) as u32, Character.saturating_sub(1) as u32)
		},

		false => (Line as u32, Character as u32),
	};

	Position::Struct { LineNumber, Column }
}
