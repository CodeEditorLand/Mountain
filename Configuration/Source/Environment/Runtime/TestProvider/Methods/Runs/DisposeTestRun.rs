//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::DisposeTestRun: leaf

impl MountainEnvironment {
/// Sends `ExtHostTesting.$disposeRun` for a removed run and marks a
	/// retained record `RunDisposed`.
	pub(crate) async fn DisposeTestRun(&self, RunID:&str) {
		let Sent =
			self.SendTestingNotification("disposeRun", json!([RunID])).await;

		if !Sent {
			return;
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		if State.Runs.Contains(RunID) {
			State.Runs.UpdateEntry(RunID, |Entry| {
				Entry.insert("phase".to_string(), json!("RunDisposed"));

				Entry.insert("disposedAt".to_string(), json!(NowMillis()));
			});
		}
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
use super::super::super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};

use super::super::super::super::Helpers::NowMillis::Fn as NowMillis;
