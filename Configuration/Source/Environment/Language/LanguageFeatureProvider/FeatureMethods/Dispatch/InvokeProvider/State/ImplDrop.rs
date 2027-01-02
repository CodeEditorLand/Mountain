//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::State::ImplDrop: sends the cancel signal when the guard is still armed

impl Drop for CancelOnDrop {
	/// Sends the cancel signal when the guard is still armed.
	fn drop(&mut self) {
		if self.Armed {
			let _ = self.Sender.send(true);
		}
	}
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
	Error::VineError::ErrorVineError as VineError,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
use super::CancelOnDrop::StateCancelOnDrop as CancelOnDrop;
