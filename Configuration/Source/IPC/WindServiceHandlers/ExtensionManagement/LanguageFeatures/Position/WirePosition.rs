//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Position::WirePosition::Fn: WirePosition

/// Builds the 1-based `lineNumber`/`column` shape the extension host expects.
///
/// `ProviderLookup::Lookup::ProvideRawValue::Fn` bypasses the FeatureMethods
/// wire conversion, so raw forwards must carry this shape themselves.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Position_:&Position::DTOPosition,
) -> Value {

	Common::Generated::ValueConverters::Position_ToWire(Position_)
}

use Common::LanguageFeature::DTO::Position;

use serde_json::Value;
