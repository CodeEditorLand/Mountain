//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::DisposeTestRun: sends `ExtHostTesting.$disposeRun` for a removed run and marks a retained record `RunDisposed`

impl MountainEnvironment {
	/// Sends `ExtHostTesting.$disposeRun` for a removed run and marks a
	/// retained record `RunDisposed`.
	pub(crate) async fn DisposeTestRun(&self, RunID: &str) {
		if !self.SendTestingNotification("disposeRun", json!([RunID])).await {
			return;
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		if State.Runs.Contains(RunID) {
			crate::MainThreadWrite!(
				State.Runs,
				UpdateEntry(RunID, move |Entry| {
					Entry.insert("phase".to_string(), json!("RunDisposed"));

					Entry.insert("disposedAt".to_string(), json!(NowMillis()));
				})
			);
		}
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::NowMillis::Fn as NowMillis,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
