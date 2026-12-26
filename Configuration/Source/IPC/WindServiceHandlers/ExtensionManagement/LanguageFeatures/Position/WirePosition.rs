//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Position::WirePosition::Fn: WirePosition

/// Builds the 1-based `lineNumber`/`column` shape the extension host expects.
///
/// `ProviderLookup::Lookup::ProvideRawValue::Fn` bypasses the FeatureMethods
/// wire conversion, so raw forwards must carry this shape themselves.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Position_:&Position::Struct,
) -> Value {

	json!({
		"column": Position_.Column.saturating_add(1),
		"lineNumber": Position_.LineNumber.saturating_add(1),
	})
}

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
