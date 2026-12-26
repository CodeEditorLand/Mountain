//! # LibraryMountain::Environment::Runtime::TestProvider::Methods::Runs::RetainFinishedRunsAndDispose: leaf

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
