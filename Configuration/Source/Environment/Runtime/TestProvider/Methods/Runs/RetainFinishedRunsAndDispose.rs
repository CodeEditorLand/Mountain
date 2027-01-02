//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::RetainFinishedRunsAndDispose: retains the most recent finished runs and tells the extension host to dispose every pruned run (`ExtHostTesting.$disposeRun`)

impl MountainEnvironment {
	/// Retains the most recent finished runs and tells the extension host to
	/// dispose every pruned run (`ExtHostTesting.$disposeRun`).
	pub(crate) async fn RetainFinishedRunsAndDispose(&self) {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Before = State.Runs.Keys();

		#[cfg(not(feature = "ReactorMainThread"))]
		State.RetainFinishedRuns();

		#[cfg(feature = "ReactorMainThread")]
		State.RetainFinishedRuns().await;

		let After = State.Runs.Keys();

		for RunID in Before {
			if !After.contains(&RunID) {
				self.DisposeTestRun(&RunID).await;
			}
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

use super::super::super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
