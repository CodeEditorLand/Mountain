//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::PublishDefaultRunProfiles: leaf

impl MountainEnvironment {

	/// Sends the current default-profile map to the extension host
	/// (`ExtHostTesting.$setDefaultRunProfiles`).
	pub(crate) async fn PublishDefaultRunProfiles(&self) {
		let Profiles = self.DefaultRunProfiles();

		let _ = self
			.SendTestingNotification("setDefaultRunProfiles", json!([Profiles]))
			.await;
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	Testing,
	Testing::Trait as _,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
