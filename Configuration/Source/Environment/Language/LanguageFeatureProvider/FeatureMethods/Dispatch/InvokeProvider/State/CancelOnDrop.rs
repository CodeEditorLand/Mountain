//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::State::CancelOnDrop: leaf

/// Flips the watch signal on drop unless disarmed, so a dropped forward
/// future still cancels the in-flight side-car request.
pub(crate) struct Struct {

	/// Watch sender whose `true` value cancels the forward.
	pub(crate) Sender:watch::Sender<bool>,

	/// Whether drop should send the cancel signal.
	pub(crate) Armed:bool,
}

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
