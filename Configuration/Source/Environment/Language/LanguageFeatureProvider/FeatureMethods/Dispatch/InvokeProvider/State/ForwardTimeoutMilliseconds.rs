//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::State::ForwardTimeoutMilliseconds: leaf

/// Per-forward timeout in milliseconds.
pub(crate) const Const:u64 = 5000;

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use tokio::sync::watch;

use Vine::{
	Client::Dispatch::SendRequest::Cancellable,
	Error::VineError::Enum as VineError,
};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
