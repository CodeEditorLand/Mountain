//! # LibraryMountain::Environment::Runtime::TestProvider::Contract::ImplTesting: registers a test controller owned by `cocoon-main` and emits `TestRegistered`

#[async_trait]
impl Testing::QualityTesting for MountainEnvironment {
	/// Registers a test controller owned by `cocoon-main` and emits
	/// `TestRegistered`.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the event cannot be emitted.
	async fn RegisterTestController(
		&self,

		ControllerID: String,

		Label: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[TestProvider] Registering test controller '{}' with label '{}'",
			ControllerID,
			Label
		);

		let ControllerState =
			TestControllerState::TestProviderTestControllerState {
				ControllerIdentifier: ControllerID.clone(),

				IsActive: true,

				Label: Label.clone(),

				SideCarIdentifier: Some("cocoon-main".to_string()),

				SupportedTestTypes: vec![
					"unit".to_string(),
					"integration".to_string(),
				],
			};

		if let Err(Refusal) = self
			.ApplicationState
			.TestProviderState
			.read()
			.Registrations
			.Register_Test(&ControllerID, "cocoon-main")
		{
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "TestController".to_string(),

				Reason: Refusal.Message,
			});
		}

		#[cfg(not(feature = "ReactorTestProvider"))]
		let _ = {
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

			StateGuard
				.Controllers
				.insert(ControllerID.clone(), ControllerState);

			drop(StateGuard);
		};

		#[cfg(feature = "ReactorTestProvider")]
		let _ = {
			let Handle =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			Handle
				.InsertController(ControllerID.clone(), ControllerState)
				.await;
		};

		// Mirror into the shared MainThread testing registry so profile and
		// run-update operations keyed by the controller id see it.
		let MainThreadControllers =
			&self.ApplicationState.Feature.MainThread.Testing.Controllers;

		crate::MainThreadWrite!(
			MainThreadControllers,
			Insert(
				ControllerID.clone(),
				json!({
					"capabilities": 0,
					"controllerID": ControllerID,
					"label": Label,
				}),
			)
		);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestRegistered.AsStr(),
				json!({ "ControllerIdentifier": ControllerID }),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit test registration event: {}",
						Error
					),
				}
			})?;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::TestsControllerCreated.AsStr(),
			json!({
				"capabilities": 0,
				"controllerID": ControllerID,
				"label": Label,
			}),
		);

		dev_log!(
			"extensions",
			"[TestProvider] Test controller '{}' registered successfully",
			ControllerID
		);

		Ok(())
	}

	/// Starts a test run for the named controller.
	///
	/// Proxied controllers run through Cocoon; controllers without a sidecar
	/// are marked `Skipped`.
	///
	/// # Errors
	///
	/// Returns `TestControllerNotFound` for an unknown controller, `IPCError`
	/// when `TestRunStarted` cannot be emitted or the proxy call fails.
	async fn RunTests(
		&self,

		ControllerIdentifier: String,

		TestRunRequest: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"extensions",
			"[TestProvider] Running tests for controller '{}': {:?}",
			ControllerIdentifier,
			TestRunRequest
		);

		let ControllerState = {
			#[cfg(not(feature = "ReactorTestProvider"))]
			let Found = self
				.ApplicationState
				.TestProviderState
				.read()
				.Controllers
				.get(&ControllerIdentifier)
				.cloned();

			#[cfg(feature = "ReactorTestProvider")]
			let Found = self
				.ApplicationState
				.TestProviderState
				.read()
				.Handle
				.Controller(&ControllerIdentifier);

			match Found {
				Some(State) => State,

				None => {
					match self
						.ApplicationState
						.Feature
						.MainThread
						.Testing
						.Controllers
						.Get(&ControllerIdentifier)

					{
						Some(Record) => {
							TestControllerState::TestProviderTestControllerState {
								ControllerIdentifier:ControllerIdentifier
									.clone(),

								IsActive:true,

								Label:Record
									.get("label")
									.and_then(Value::as_str)
									.map(str::to_string)
									.unwrap_or_else(|| {
										ControllerIdentifier.clone()
									}),

								SideCarIdentifier:Some(
									"cocoon-main".to_string(),
								),

								SupportedTestTypes:vec![
									"unit".to_string(),

									"integration".to_string(),
								],
							}
						},

						None => {
							return Err(
								Error_Common::ErrorCommon::TestControllerNotFound {
									ControllerIdentifier:ControllerIdentifier
										.clone(),
								},
							);
						},
					}
				},
			}
		};

		// Use the numeric `test-run-<N>` key so `GetTestRuns` can recover the
		// numeric `TestRun.ID` and `EndTestRun`/`GetTestResults` find the run.
		let RunIdentifier = TestRunKey(crate::MainThreadNext!(
			self.ApplicationState.Feature.MainThread.Testing.NextRunID
		) as u32);

		let ProfileIdentifier = ResolveProfileIdentifier(
			self,
			&ControllerIdentifier,
			&TestRunRequest,
		);

		let Include = TestRunRequest
			.get("include")
			.or_else(|| TestRunRequest.get("testIDs"))
			.cloned()
			.unwrap_or_else(|| json!([ControllerIdentifier.clone()]));

		let Exclude = TestRunRequest
			.get("exclude")
			.or_else(|| TestRunRequest.get("excludeExtIds"))
			.cloned()
			.unwrap_or_else(|| json!([]));

		let Group = TestRunRequest.get("group").cloned().unwrap_or(Value::Null);

		let PreserveFocus = TestRunRequest
			.get("preserveFocus")
			.cloned()
			.unwrap_or_else(|| json!(true));

		let Continuous = TestRunRequest
			.get("continuous")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let TestRunRecord = TestRun::TestProviderTestRun {
			ControllerIdentifier: ControllerIdentifier.clone(),

			Results: bbtree::unsync::BBTreeMap::new(),

			RunIdentifier: RunIdentifier.clone(),

			StartedAt: NowMillis(),

			Status: TestRunStatus::TestProviderTestRunStatusEnumType::Queued,
		};

		#[cfg(not(feature = "ReactorTestProvider"))]
		let _ = {
			let mut StateGuard =
				self.ApplicationState.TestProviderState.write();

			StateGuard.ActiveRuns.insert(RunIdentifier.clone(), TestRunRecord);
		};

		#[cfg(feature = "ReactorTestProvider")]
		let _ = {
			let Handle =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			Handle.InsertRun(RunIdentifier.clone(), TestRunRecord).await;
		};

		// Mirror the run in the shared MainThread testing registry so the
		// ext host's `$applyTestRunUpdates` notifications (which key on the
		// run id) land on the same record and can flow back to Sky.
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Testing.Runs,
			Insert(
				RunIdentifier.clone(),
				json!({
					"continuous": Continuous,
					"controllerID": ControllerIdentifier,
					"exclude": Exclude,
					"group": Group,
					"include": Include,
					"phase": "RunStarted",
					"preserveFocus": PreserveFocus,
					"profileId": ProfileIdentifier,
					"results": {},
					"runId": RunIdentifier,
					"startedAt": NowMillis(),
					"status": "running",
					"tasks": {},
				}),
			)
		);

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunStarted.AsStr(),
			json!({
				"continuous": Continuous,
				"controllerID": ControllerIdentifier,
				"exclude": Exclude,
				"id": RunIdentifier,
				"include": Include,
				"preserveFocus": PreserveFocus,
				"profileId": ProfileIdentifier,
				"runId": RunIdentifier,
				"source": "providerRunTests",
			}),
		) {
			#[cfg(not(feature = "ReactorTestProvider"))]
			let _ = {
				self.ApplicationState
					.TestProviderState
					.write()
					.ActiveRuns
					.remove(&RunIdentifier);
			};

			#[cfg(feature = "ReactorTestProvider")]
			let _ = {
				let Handle = self
					.ApplicationState
					.TestProviderState
					.read()
					.Handle
					.clone();

				Handle.RemoveRun(&RunIdentifier).await;
			};

			crate::MainThreadWrite!(
				self.ApplicationState.Feature.MainThread.Testing.Runs,
				Remove(&RunIdentifier)
			);

			return Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Failed to emit test run started event: {}",
					Error
				),
			});
		}

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestRunStarted.AsStr(),

			json!({ "ControllerIdentifier": ControllerIdentifier, "RunIdentifier": RunIdentifier }),
		) {
			#[cfg(not(feature = "ReactorTestProvider"))]
			let _ = {
				self.ApplicationState
					.TestProviderState
					.write()
					.ActiveRuns
					.remove(&RunIdentifier);
			};

			#[cfg(feature = "ReactorTestProvider")]
			let _ = {
				let Handle = self
					.ApplicationState
					.TestProviderState
					.read()
					.Handle
					.clone();

				Handle.RemoveRun(&RunIdentifier).await;
			};

			crate::MainThreadWrite!(
				self.ApplicationState.Feature.MainThread.Testing.Runs,

				Remove(&RunIdentifier)
			);

			return Err(Error_Common::ErrorCommon::IPCError {
				Description:format!(
					"Failed to emit test run started event: {}",

					Error
				),
			});
		}

		match &ControllerState.SideCarIdentifier {
			Some(SideCarIdentifier) => {
				Self::RunProxiedTests(
					self,
					SideCarIdentifier,
					&ControllerIdentifier,
					&ProfileIdentifier,
					&RunIdentifier,
					TestRunRequest,
				)
				.await?;
			},

			None => {
				dev_log!(
					"extensions",
					"warn: [TestProvider] Native test controllers not yet \
					 implemented for '{}'",
					ControllerIdentifier
				);

				let _ = Self::UpdateRunStatus(
					self,
					&RunIdentifier,
					TestRunStatus::TestProviderTestRunStatusEnumType::Skipped,
				)
				.await;

				let Reason = "native test controller has no runner: Mountain \
				              has no in-process test runner and the controller \
				              has no ext-host sidecar";

				crate::MainThreadWrite!(
					self.ApplicationState.Feature.MainThread.Testing.Runs,
					Update(&RunIdentifier, move |Entry| {
						if let Some(Object) = Entry.as_object_mut() {
							Object
								.insert("status".to_string(), json!("skipped"));

							Object
								.insert("unsupported".to_string(), json!(true));

							Object.insert("reason".to_string(), json!(Reason));

							Object.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						}
					})
				);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&self.ApplicationHandle,
					SkyEvent::Enum::TestsRunEnded.AsStr(),
					json!({
						"controllerID": ControllerIdentifier,
						"reason": Reason,
						"results": {},
						"runId": RunIdentifier,
						"status": "skipped",
						"unsupported": true,
					}),
				);

				#[cfg(not(feature = "ReactorTestProvider"))]
				let _ = {
					self.ApplicationState
						.TestProviderState
						.write()
						.ActiveRuns
						.remove(&RunIdentifier);
				};

				#[cfg(feature = "ReactorTestProvider")]
				let _ = {
					let Handle = self
						.ApplicationState
						.TestProviderState
						.read()
						.Handle
						.clone();

					Handle.RemoveRun(&RunIdentifier).await;
				};

				let _ = self.PublishTestRunResults(&RunIdentifier).await;

				self.RetainFinishedRunsAndDispose().await;
			},
		}

		Ok(())
	}

	/// Registers a test follow-up provider in the MainThread service registry.
	async fn RegisterTestFollowupProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if let Err(Refusal) = self
			.ApplicationState
			.TestProviderState
			.read()
			.Registrations
			.Register_Test(
				&format!("followup:{}", ProviderHandle),
				&SideCarIdentifier,
			) {
			return Err(Error_Common::ErrorCommon::ProviderRegistration {
				ProviderType: "TestFollowupProvider".to_string(),

				Reason: Refusal.Message,
			});
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.TestFollowupProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"handle": ProviderHandle,
					"kind": "testFollowupProviderRegistered",
					"sidecar": SideCarIdentifier,
				}),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit test follow-up provider event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Creates a numeric-handle test run for `ControllerID`.
	async fn CreateTestRun(
		&self,

		ControllerID: String,

		Request: Value,
	) -> Result<u32, Error_Common::ErrorCommon> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::ErrorCommon::TestControllerNotFound {
				ControllerIdentifier: ControllerID,
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let RunID = crate::MainThreadNext!(State.NextRunID) as u32;

		let RunKey = TestRunKey(RunID);

		let ProfileID = Request
			.get("profileId")
			.or_else(|| Request.get("profileID"))
			.or_else(|| Request.get("profile"))
			.map(TaskIDOf)
			.unwrap_or_default();

		let IsDebug =
			Request.get("isDebug").and_then(Value::as_bool).unwrap_or(false);

		crate::MainThreadWrite!(
			State.Runs,
			Insert(
				RunKey.clone(),
				json!({
					"controllerID": ControllerID,
					"exclude": Request.get("exclude").cloned().unwrap_or_else(|| json!([])),
					"include": Request.get("include").cloned().unwrap_or(Value::Null),
					"isDebug": IsDebug,
					"phase": "RunStarted",
					"profileId": ProfileID,
					"results": {},
					"runId": RunKey,
					"startedAt": Hosted::Time::Now_Millis::Fn(),
					"status": "queued",
					"tasks": {},
				}),
			)
		);

		if let Err(Error) = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunStarted.AsStr(),
			json!({
				"controllerID": ControllerID,
				"isDebug": IsDebug,
				"profileId": ProfileID,
				"runId": RunKey,
			}),
		) {
			crate::MainThreadWrite!(State.Runs, Remove(&RunKey));

			return Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Failed to emit test run started event: {}",
					Error
				),
			});
		}

		Ok(RunID)
	}

	/// Ends the numeric-handle test run identified by `RunID`.
	async fn EndTestRun(
		&self,

		RunID: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let RunKey = TestRunKey(RunID);

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(&RunKey) else {
			return Err(Error_Common::ErrorCommon::TestRunNotFound {
				RunIdentifier: RunKey,
			});
		};

		let ControllerID = Run
			.get("controllerID")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Results = Run.get("results").cloned().unwrap_or_else(|| json!({}));

		let Status = RunStatusFromResults(&Results);

		crate::MainThreadWrite!(
			State.Runs,
			Update(&RunKey, move |Entry| {
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"status".to_string(),
						Value::String(Status.to_string()),
					);

					Object.insert(
						"finishedAt".to_string(),
						json!(Hosted::Time::Now_Millis::Fn()),
					);
				}
			})
		);

		let EmitResult = self.ApplicationHandle.emit(
			SkyEvent::Enum::TestsRunEnded.AsStr(),
			json!({
				"controllerID": ControllerID,
				"results": Results,
				"runId": RunKey,
				"status": Status,
			}),
		);

		#[cfg(not(feature = "ReactorTestProvider"))]
		let _ = {
			self.ApplicationState
				.TestProviderState
				.write()
				.ActiveRuns
				.remove(&RunKey);
		};

		#[cfg(feature = "ReactorTestProvider")]
		let _ = {
			let Handle =
				self.ApplicationState.TestProviderState.read().Handle.clone();

			Handle.RemoveRun(&RunKey).await;
		};

		let _ = self.PublishTestRunResults(&RunKey).await;

		self.RetainFinishedRunsAndDispose().await;

		EmitResult.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Failed to emit test run ended event: {}",
					Error
				),
			}
		})?;

		Ok(())
	}

	/// Publishes per-test results for the numeric-handle run `RunID`.
	async fn PublishTestResults(
		&self,

		RunID: u32,

		Results: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		let RunKey = TestRunKey(RunID);

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let Some(Run) = State.Runs.Get(&RunKey) else {
			return Err(Error_Common::ErrorCommon::TestRunNotFound {
				RunIdentifier: RunKey,
			});
		};

		let ControllerID = Run
			.get("controllerID")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let mut Records: Vec<(String, Value)> = Vec::new();

		let mut Updates: Vec<Value> = Vec::new();

		for (Index, Result) in Results.iter().enumerate() {
			let TestID = TestIDOf(Result, &format!("result-{}", Index));

			let mut Record = Result.clone();

			if let Some(Object) = Record.as_object_mut() {
				Object.insert("testID".to_string(), json!(TestID));

				Object.insert("taskId".to_string(), json!("run"));
			}

			Records.push((TestID, Record));
		}

		let RecordsForUpdate = Records.clone();

		crate::MainThreadWrite!(
			State.Runs,
			UpdateEntry(&RunKey, move |Run| {
				let ResultsMap = Run
					.entry("results".to_string())
					.or_insert_with(|| json!({}));

				if let Some(Object) = ResultsMap.as_object_mut() {
					for (TestID, Record) in &RecordsForUpdate {
						Object.insert(TestID.clone(), Record.clone());
					}
				}
			})
		);

		for (TestID, Record) in &Records {
			let StateValue =
				Record.get("state").and_then(Value::as_u64).unwrap_or(0);

			let Label = Record
				.get("name")
				.or_else(|| Record.get("fullName"))
				.or_else(|| Record.get("label"))
				.and_then(Value::as_str)
				.unwrap_or(TestID.as_str())
				.to_string();

			Updates.push(json!({
				"tests": [{
					"extID": TestID,
					"label": Label,
					"range": null,
					"tags": [],
				}],
				"type": "tests",
			}));

			Updates.push(json!({
				"duration": Record.get("duration").cloned().unwrap_or(Value::Null),
				"state": StateValue,
				"taskId": "run",
				"testID": TestID,
				"type": "state",
			}));

			self.ApplicationHandle
				.emit(
					SkyEvent::Enum::TestsResult.AsStr(),
					json!({
						"controllerID": ControllerID,
						"duration": Record.get("duration").cloned().unwrap_or(Value::Null),
						"message": Record.get("message").cloned().unwrap_or(Value::Null),
						"runId": RunKey,
						"state": StateValue,
						"stateName": ResultStateName(StateValue),
						"taskId": "run",
						"testID": TestID,
					}),
				)
				.map_err(|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to emit test result event: {}",
							Error
						),
					}
				})?;
		}

		if !Updates.is_empty() {
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&self.ApplicationHandle,
				"sky://tests/run-updated",
				json!({
					"controllerID": ControllerID,
					"runId": RunKey,
					"updates": Updates,
				}),
			);
		}

		Ok(())
	}

	/// Replaces/merges the test items reported by `ControllerID`.
	async fn UpdateTestItems(
		&self,

		ControllerID: String,

		Items: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::ErrorCommon::TestControllerNotFound {
				ControllerIdentifier: ControllerID,
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Count = 0usize;

		for (Index, Item) in Items.iter().enumerate() {
			let TestID = TestIDOf(Item, &format!("item-{}", Index));

			let mut Stored = Item.clone();

			if let Some(Object) = Stored.as_object_mut() {
				Object.insert("controllerID".to_string(), json!(ControllerID));
			}

			crate::MainThreadWrite!(State.Items, Insert(TestID, Stored));

			Count += 1;
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerID": ControllerID,
					"count": Count,
					"kind": "testItemsUpdated",
				}),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit test items update event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Returns the stored test runs and per-test results.
	async fn GetTestResults(&self) -> Result<Value, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let RunIDs = State.Runs.Keys();

		let mut Runs = serde_json::Map::new();

		let mut Results: Vec<Value> = Vec::new();

		for RunID in RunIDs {
			let Some(Run) = State.Runs.Get(&RunID) else {
				continue;
			};

			let ControllerID = Run
				.get("controllerID")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if let Some(ResultsMap) =
				Run.get("results").and_then(Value::as_object)
			{
				for (TestID, Result) in ResultsMap {
					let mut Entry = Result.clone();

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"controllerID".to_string(),
							json!(ControllerID),
						);

						Object.insert("runId".to_string(), json!(RunID));

						Object
							.entry("testID".to_string())
							.or_insert_with(|| json!(TestID));
					}

					Results.push(Entry);
				}
			}

			Runs.insert(RunID, Run);
		}

		let ProviderRuns: Vec<Value> = {
			let MapRuns = |ActiveRuns: &bbtree::unsync::BBTreeMap<
				String,
				TestRun::TestProviderTestRun,
			>| {
				ActiveRuns
					.iter()
					.map(|(RunID, Run)| {
						let Results: Vec<Value> = Run
							.Results
							.values()
							.filter_map(|Each| serde_json::to_value(Each).ok())
							.collect();

						json!({
							"controllerID": Run.ControllerIdentifier,
							"results": Results,
							"runId": RunID,
							"status": Run.Status,
						})
					})
					.collect::<Vec<Value>>()
			};

			#[cfg(not(feature = "ReactorTestProvider"))]
			{
				MapRuns(
					&self.ApplicationState.TestProviderState.read().ActiveRuns,
				)
			}

			#[cfg(feature = "ReactorTestProvider")]
			{
				self.ApplicationState
					.TestProviderState
					.read()
					.Handle
					.Read(|Snapshot| MapRuns(&Snapshot.ActiveRuns))
			}
		};

		Ok(json!({
			"providerRuns": ProviderRuns,
			"results": Results,
			"runs": Value::Object(Runs),
		}))
	}

	/// Returns every test item reported by `ControllerID`.
	async fn GetTestItems(
		&self,

		ControllerID: String,
	) -> Result<
		Vec<Testing::DTO::Item::TestItem::ItemTestItem>,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Items: Vec<Testing::DTO::Item::TestItem::ItemTestItem> =
			Vec::new();

		for Key in State.Items.Keys() {
			let Some(Stored) = State.Items.Get(&Key) else {
				continue;
			};

			if Stored
				.get("controllerID")
				.and_then(Value::as_str)
				.map(|Owner| Owner == ControllerID.as_str())
				.unwrap_or(false)
			{
				Items.push(TestItemOf(&Stored));
			}
		}

		if Items.is_empty() && !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::ErrorCommon::TestControllerNotFound {
				ControllerIdentifier: ControllerID,
			});
		}

		Ok(Items)
	}

	/// Reverse-calls Cocoon `test.refreshTests` for `ControllerID` and emits a
	/// refresh payload for Sky.
	async fn RefreshTestController(
		&self,

		ControllerID: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !ControllerKnown(self, &ControllerID) {
			return Err(Error_Common::ErrorCommon::TestControllerNotFound {
				ControllerIdentifier: ControllerID,
			});
		}

		// Resolve the owning sidecar from the provider registry; a controller
		// known only through the MainThread registry is ext-host backed.
		let SideCar = {
			#[cfg(not(feature = "ReactorTestProvider"))]
			let SideCar = {
				let StateGuard = self.ApplicationState.TestProviderState.read();

				match StateGuard.Controllers.get(&ControllerID) {
					Some(Controller) => Controller.SideCarIdentifier.clone(),

					None => Some("cocoon-main".to_string()),
				}
			};

			#[cfg(feature = "ReactorTestProvider")]
			let SideCar = {
				let StateGuard = self.ApplicationState.TestProviderState.read();

				match StateGuard.Handle.Controller(&ControllerID) {
					Some(Controller) => Controller.SideCarIdentifier,

					None => Some("cocoon-main".to_string()),
				}
			};

			SideCar
		};

		// Record the refresh request in the shared MainThread testing
		// registry so `GetTestResults`/Sky can observe the reverse state.
		let MainThreadControllers =
			&self.ApplicationState.Feature.MainThread.Testing.Controllers;

		if MainThreadControllers.Contains(&ControllerID) {
			crate::MainThreadWrite!(
				MainThreadControllers,
				UpdateEntry(&ControllerID, move |Controller| {
					Controller.insert(
						"refreshStatus".to_string(),
						json!("refreshing"),
					);

					Controller.insert(
						"refreshRequestedAt".to_string(),
						json!(NowMillis()),
					);
				})
			);
		}

		// A controller without a sidecar is native and has no runner/refresh
		// handler: record and announce the explicit unsupported state instead
		// of pretending a refresh ran.
		if SideCar.is_none() {
			if MainThreadControllers.Contains(&ControllerID) {
				crate::MainThreadWrite!(
					MainThreadControllers,
					UpdateEntry(&ControllerID, move |Controller| {
						Controller.insert(
							"refreshStatus".to_string(),
							json!("unsupported"),
						);

						Controller.insert(
							"refreshFinishedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);
			}

			self.ApplicationHandle
				.emit(
					SkyEvent::Enum::TestPayload.AsStr(),
					json!({
						"controllerID": ControllerID,
						"kind": "refreshTestController",
						"reason": "native test controller has no runner to refresh",
						"status": "unsupported",
					}),
				)
				.map_err(|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to emit test controller refresh event: {}",
							Error
						),
					}
				})?;

			return Ok(());
		}

		if let Err(Error) = Vine::Client::Dispatch::SendRequest::Fn(
			&SideCar.unwrap_or_default(),
			"test.refreshTests".to_string(),
			json!({ "controllerID": ControllerID }),
			30_000,
		)
		.await
		{
			if MainThreadControllers.Contains(&ControllerID) {
				let ErrorForUpdate = format!("{:?}", Error);

				crate::MainThreadWrite!(
					MainThreadControllers,
					UpdateEntry(&ControllerID, move |Controller| {
						Controller.insert(
							"refreshStatus".to_string(),
							json!("failed"),
						);

						Controller.insert(
							"lastRefreshError".to_string(),
							json!(ErrorForUpdate),
						);

						Controller.insert(
							"refreshFinishedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);
			}

			let Description = format!(
				"Failed to refresh test controller '{}': {}",
				ControllerID, Error
			);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&self.ApplicationHandle,
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerID": ControllerID,
					"error": Description,
					"kind": "refreshTestController",
					"status": "failed",
				}),
			);

			return Err(Error_Common::ErrorCommon::IPCError { Description });
		}

		if MainThreadControllers.Contains(&ControllerID) {
			crate::MainThreadWrite!(
				MainThreadControllers,
				UpdateEntry(&ControllerID, move |Controller| {
					Controller.insert(
						"refreshStatus".to_string(),
						json!("completed"),
					);

					Controller.insert(
						"lastRefreshedAt".to_string(),
						json!(NowMillis()),
					);

					Controller.insert(
						"refreshFinishedAt".to_string(),
						json!(NowMillis()),
					);

					let Count = Controller
						.get("refreshCount")
						.and_then(Value::as_u64)
						.unwrap_or(0)
						+ 1;

					Controller.insert("refreshCount".to_string(), json!(Count));
				})
			);
		}

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TestPayload.AsStr(),
				json!({
					"controllerID": ControllerID,
					"kind": "refreshTestController",
					"status": "completed",
				}),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit test controller refresh event: {}",
						Error
					),
				}
			})?;

		Ok(())
	}

	/// Returns the numeric-handle runs stored in the MainThread testing state.
	async fn GetTestRuns(
		&self,
	) -> Result<
		Vec<Testing::DTO::Run::TestRun::RunTestRun>,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Testing;

		let mut Runs: Vec<Testing::DTO::Run::TestRun::RunTestRun> = Vec::new();

		for Key in State.Runs.Keys() {
			let Some(Run) = State.Runs.Get(&Key) else {
				continue;
			};

			let Name = Run
				.get("name")
				.or_else(|| Run.get("label"))
				.and_then(Value::as_str)
				.map(str::to_string);

			let IsDebug =
				Run.get("isDebug").and_then(Value::as_bool).unwrap_or(false);

			Runs.push(Testing::DTO::Run::TestRun::RunTestRun {
				Completed: Run.get("finishedAt").is_some()
					|| matches!(
						Run.get("status").and_then(Value::as_str).unwrap_or(""),
						"passed" | "failed" | "skipped" | "errored"
					),
				ControllerID: Run
					.get("controllerID")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				ID: Key
					.strip_prefix("test-run-")
					.and_then(|Text| Text.parse::<u32>().ok())
					.unwrap_or(0),
				IsDebug,
				Name,
			});
		}

		Runs.sort_by_key(|Run| Run.ID);

		Ok(Runs)
	}

	/// Subscribes to test-item changes.
	async fn OnDidChangeTestItems(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"tests.onDidChangeTestItems",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-run creation.
	async fn OnDidCreateTestRun(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"tests.onDidCreateTestRun",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-run completion.
	async fn OnDidEndTestRun(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"tests.onDidEndTestRun",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to test-result changes.
	async fn OnDidChangeTestResults(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"tests.onDidChangeTestResults",
			ListenerHandle,
		);

		Ok(())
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

use super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	Helpers::{
		ControllerKnown::Fn as ControllerKnown,
		NowMillis::Fn as NowMillis,
		ResolveProfileIdentifier::Fn as ResolveProfileIdentifier,
		ResultStateName::Fn as ResultStateName,
		RunStatusFromResults::Fn as RunStatusFromResults,
		TaskIDOf::Fn as TaskIDOf,
		TestIDOf::Fn as TestIDOf,
		TestItemOf::Fn as TestItemOf,
		TestRunKey::Fn as TestRunKey,
	},
	TestControllerState,
	TestRun,
	TestRunStatus,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
