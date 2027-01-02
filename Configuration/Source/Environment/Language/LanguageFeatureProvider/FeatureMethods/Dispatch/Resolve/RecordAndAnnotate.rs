//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::RecordAndAnnotate: records the reply's cache id (`ItemProvided`) and annotates it with the provider handle

/// Records the reply's cache id (`ItemProvided`) and annotates it with the
/// provider handle.
pub(crate) fn Fn(
	ProviderKind: ProviderType::DTOProviderType,

	Handle: Option<u32>,

	Reply: Value,
) -> Value {
	let Some(Handle) = Handle else {
		return Reply;
	};

	if let Some(Kind) =
		Lifecycle::Types::Kind::TypesKindEnum::FromProvider(ProviderKind)
	{
		let _ = Lifecycle::RecordItem(Handle, Kind, &Reply);
	}

	Annotate::Fn(Handle, Reply)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::Annotate;
