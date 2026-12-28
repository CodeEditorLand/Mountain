//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl::ImplMountainService: MountainService trait
//!
//! ## Contract
//!
//! - Implements the generated `MountainService` gRPC trait:
//!   `open_channel_from_cocoon`, `process_cocoon_request`,
//!   `send_cocoon_notification` and `cancel_operation`.
//! - `process_cocoon_request` validates, parses, registers a cancellation token
//!   and dispatches through `Track::SideCarRequest::Fn`.
//! - `send_cocoon_notification` dispatches explicit atoms first, then any
//!   method claimed by a Track domain, then logs `notif-drop` and emits
//!   `cocoon:<method>`.
//! - `MUST` map failures to JSON-RPC error responses (`-32700` parse, `-32602`
//!   invalid params, `-32000` server failure, `-32004` not-found-like
//!   filesystem failure, `-32800` cancelled, `-32603` serialization failure).
//!
//! ## Limits
//!
//! - Does not authenticate or authorize callers; transport limits are set by
//!   the tonic server in `Initialize`.
//! - Unhandled notifications return `Ok(Empty)` after logging and emitting.

#[tonic::async_trait]
impl MountainService for Struct {
	type OpenChannelFromCocoonStream = std::pin::Pin<
		Box<
			dyn tonic::codegen::tokio_stream::Stream<
					Item = Result<Vine::Generated::Envelope, tonic::Status>,
				> + Send
				+ 'static,
		>,
	>;

	/// Opens a bidirectional streaming channel from Cocoon.
	///
	/// Each inbound `Envelope` routes the same way as its unary counterpart:
	/// `Notification` to `send_cocoon_notification`; `Request` to
	/// `process_cocoon_request` with the response pushed back via `OutTx`;
	/// `Response` logged and ignored; `Cancel` to `cancel_operation`. The
	/// outbound sender registers in `RPC::CocoonService::CHANNEL_REGISTRY`
	/// under a process-unique channel id so other subsystems can push frames
	/// to the Cocoon peer over this stream.
	async fn open_channel_from_cocoon(
		&self,

		request:tonic::Request<tonic::Streaming<Vine::Generated::Envelope>>,
	) -> Result<tonic::Response<Self::OpenChannelFromCocoonStream>, tonic::Status>
	{
		let ChannelID = crate::RPC::Cocoon::CocoonService::NextChannelID::Const
			.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

		let (OutTx, OutRx) =
			tokio::sync::mpsc::channel::<Vine::Generated::Envelope>(1024);

		let _ = crate::RPC::Cocoon::CocoonService::CHANNEL_REGISTRY::Const
			.insert(ChannelID, OutTx.clone());

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] open_channel_from_cocoon channel_id={}",
			ChannelID
		);

		SpawnCocoonChannelReadPump::Fn(
			self.clone(),
			ChannelID,
			request.into_inner(),
			OutTx,
		);

		use futures_util::StreamExt;

		Ok(tonic::Response::new(Box::pin(
			tokio_stream::wrappers::ReceiverStream::new(OutRx).map(Ok),
		)))
	}

	/// Handles generic request-response RPCs from Cocoon.
	/// Every request registers a cancellation token in `ActiveOperations`
	/// keyed by the wire `RequestIdentifier` (allocated by Cocoon's
	/// `generateRequestID`). `cancel_operation` fires the token; the dispatch
	/// future is raced against it with `tokio::select!`, so a
	/// `CancelOperation` from Cocoon aborts the in-flight dispatch and
	/// returns a `-32800` (request cancelled) error response. The entry is
	/// unregistered on every exit path, so the map stays bounded by the
	/// number of in-flight requests.
	async fn process_cocoon_request(
		&self,

		request:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		let RequestData = request.into_inner();

		let MethodName = RequestData.method.clone();

		let RequestIdentifier = RequestData.request_identifier;

		let ReceiveInstant = std::time::Instant::now();

		dev_log!(
			"grpc-verbose",
			"[MountainVinegRPCService] recv id={} method={} size={}B",
			RequestIdentifier,
			MethodName,
			RequestData.parameter.len()
		);

		let IsHotRPC = matches!(
			MethodName.as_str(),
			"$tree:register"
				| "tree.register"
				| "Configuration.Inspect"
				| "Command.Execute"
		);

		if IsHotRPC {
			dev_log!(
				"rpc-latency",
				"[LandFix:RPC] grpc-recv method={} id={} size={} t_ns={}",
				MethodName,
				RequestIdentifier,
				RequestData.parameter.len(),
				std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_nanos())
					.unwrap_or(0)
			);
		}

		match self.ValidateRequest(&RequestData) {
			Err(status) => {
				dev_log!(
					"grpc",
					"warn: [MountainVinegRPCService] Request validation \
					 failed: {}",
					status
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": status.message(), "method": &MethodName }),
				)
				.ok();

				return Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,
					-32602,
					status.message().to_string(),
					ErrorData,
				)));
			},

			Ok(_) => {},
		}

		// Skip the serde parse (and its `Value` tree allocation) for the
		// empty / trivially-empty parameter payloads that fire-and-forget
		// and parameterless methods send. Full per-method lazy
		// deserialization would require threading raw bytes through
		// `Track::SideCarRequest::Fn`.
		let ParametersValue:Value = match RequestData.parameter.as_slice() {
			b"" | b"null" => Value::Null,

			b"{}" => Value::Object(serde_json::Map::new()),

			_ => {
				let Limit = Hosted::Boundary::Limit::Default::Fn();

				let Decoded = std::str::from_utf8(&RequestData.parameter)
					.map_err(|Error| Error.to_string())
					.and_then(|Text| {
						Hosted::Boundary::Decode::Fn(Text, &Limit)
							.map_err(|Error| Error.to_string())
					});

				M!(Take_Ok(Decoded, v, e, {
					let msg = format!(
						"Failed to deserialize parameters for method \
							 '{}': {}",
						MethodName, e
					);

					dev_log!("grpc", "error: {}", msg);

					let ErrorData = serde_json::to_vec(
						&json!({ "method": &MethodName, "detail": e.to_string() }),
					)
					.ok();

					return Ok(Response::new(Self::CreateErrorResponse(
						RequestIdentifier,
						-32700,
						msg,
						ErrorData,
					)));
				}))
			},
		};

		// Register this request so `cancel_operation` can abort it: Cocoon's
		// `MountainClientService.cancelOperation(requestIdentifier)` sends
		// the same wire id, the lookup fires this token, and the `select!`
		// below drops the in-flight dispatch future.
		let CancellationToken = self.RegisterOperation(RequestIdentifier).await;

		let DispatchFuture = Track::SideCarRequest::Fn(
			self.ApplicationHandle.clone(),
			self.RunTime.clone(),
			"cocoon-main",
			MethodName.clone(),
			ParametersValue,
		);

		let DispatchResult = tokio::select! {
			_ = CancellationToken.cancelled() => {
				self.UnregisterOperation(RequestIdentifier).await;

				dev_log!(
					"grpc",

					"[MountainVinegRPCService] Request [ID: {}] '{}' cancelled before completion",

					RequestIdentifier,

					MethodName
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "method": &MethodName, "detail": "cancelled via CancelOperation" }),
				)
				.ok();

				return Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,

					-32800,

					format!("Request '{}' cancelled", MethodName),

					ErrorData,
				)));
			},

			Result_ = DispatchFuture => Result_,
		};

		self.UnregisterOperation(RequestIdentifier).await;

		match DispatchResult {
			Ok(SuccessfulResult) => {
				if IsHotRPC {
					dev_log!(
						"rpc-latency",
						"[LandFix:RPC] dispatched method={} id={} elapsed={}ms",
						MethodName,
						RequestIdentifier,
						ReceiveInstant.elapsed().as_millis()
					);
				}

				dev_log!(
					"grpc-verbose",
					"[MountainVinegRPCService] Request [ID: {}] completed \
					 successfully",
					RequestIdentifier
				);

				Ok(Response::new(Self::CreateSuccessResponse(
					RequestIdentifier,
					&SuccessfulResult,
				)))
			},

			Err(ErrorString) => {
				let LowerError = ErrorString.to_lowercase();

				let LooksLike404 = (MethodName == "FileSystem.ReadFile"
					|| MethodName == "FileSystem.Stat"
					|| MethodName == "FileSystem.ReadDirectory")
					&& (LowerError.contains("resource not found")
						|| LowerError.contains("not found")
						|| LowerError.contains("enoent")
						|| LowerError.contains("no such file or directory")
						|| LowerError.contains("entity not found")
						|| LowerError.contains("os error 2")
						|| LowerError.contains(
							"path is outside of the registered workspace",
						)
						|| LowerError
							.contains("permission denied for operation")
						|| LowerError.contains("workspace is not trusted"));

				if LooksLike404 {
					dev_log!(
						"grpc-verbose",
						"[LandFix:MountainVinegRPC] Request [ID: {}] {} 404 \
						 (benign): {}",
						RequestIdentifier,
						MethodName,
						ErrorString
					);
				} else {
					dev_log!(
						"grpc",
						"error: [MountainVinegRPCService] Request [ID: {}] \
						 failed: {}",
						RequestIdentifier,
						ErrorString
					);
				}

				let ErrorCode = if LooksLike404 { -32004 } else { -32000 };

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &ErrorString, "method": &MethodName }),
				)
				.ok();

				Ok(Response::new(Self::CreateErrorResponse(
					RequestIdentifier,
					ErrorCode,
					ErrorString,
					ErrorData,
				)))
			},
		}
	}

	/// Handles fire-and-forget notifications from Cocoon by method name.
	async fn send_cocoon_notification(
		&self,

		request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		let NotificationData = request.into_inner();

		let MethodName = NotificationData.method;

		dev_log!(
			"grpc-verbose",
			"[MountainVinegRPCService] Received gRPC Notification: Method='{}'",
			MethodName
		);

		if MethodName.is_empty() {
			dev_log!(
				"grpc",
				"warn: [MountainVinegRPCService] Received notification with \
				 empty method name"
			);

			return Err(Status::invalid_argument(
				"Method name cannot be empty",
			));
		}

		let Parameter:Value = if NotificationData.parameter.is_empty() {
			Value::Null
		} else {
			let Limit = Hosted::Boundary::Limit::Default::Fn();

			std::str::from_utf8(&NotificationData.parameter)
				.ok()
				.and_then(|Text| {
					Hosted::Boundary::Decode::Fn(Text, &Limit).ok()
				})
				.unwrap_or(Value::Null)
		};

		Compositional::Lookup! {
				Match: MethodName.as_str(),

				Rows: {
					"extensionHostMessage" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"cocoon:extensionHostReply",

							&Parameter,

							"",

							"",
						);
					},

					"ExtensionActivated" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"cocoon:extensionActivated",

							&Parameter,

							"",

							"",
						);
					},

					"ExtensionDeactivated" => {
						dev_log!(
							"grpc",

							"[Extension] deactivated id={}",

							M!(Parameter |> Key("extensionId") |> Texted |> Or("?"))
						);
					},

					"WebviewReady" => {
						let Handle =
							M!(Parameter |> Key("handle") |> Texted |> Or("?"));

						let ViewType =
							M!(Parameter |> Key("viewType") |> Texted |> Or("?"));

						dev_log!(
							"grpc",

							"[Webview] ready handle={} viewType={}",

							Handle,

							ViewType
						);

						// Mark the webview ready in WebviewProvider state.
						#[cfg(not(feature = "ReactorSurfaceState"))]
						let _ = self
							.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Webviews
							.MarkReady(&Handle);

						#[cfg(feature = "ReactorSurfaceState")]
						let _ = self
							.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Webviews
							.MarkReady(&Handle)
							.await;

						// Emit sky://webview/ready so the workbench can react.
						let Payload = serde_json::json!({ "handle": Handle, "viewType": ViewType });

						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&self.ApplicationHandle,

							"sky://webview/ready",

							Payload,
						);
					},

					"progress.start" => {
						Vine::Server::Notification::Progress::ProgressStart::Fn(
							self, &Parameter,
						)
						.await;
					},

					"progress.report" => {
						Vine::Server::Notification::Progress::ProgressReport::Fn(
							self, &Parameter,
						)
						.await;
					},

					"progress.end" => {
						Vine::Server::Notification::Progress::ProgressEnd::Fn(self, &Parameter)
							.await;
					},

					"languages.setDocumentLanguage" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://languages/setDocumentLanguage",

							&Parameter,

							"grpc",

							"",
						);
					},

					"workspace.applyEdit" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://workspace/applyEdit",

							&Parameter,

							"",

							"",
						);
					},

					"window.showTextDocument" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://window/showTextDocument",

							&Parameter,

							"",

							"",
						);
					},

					"webview.setTitle"
					| "webview.setIconPath"
					| "webview.setHtml"
					| "webview.setOptions"
					| "webview.updateView"
					| "webview.reveal" => {
						Vine::Server::Notification::Webview::WebviewLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"window.createTerminal" => {
						Vine::Server::Notification::Terminal::WindowCreateTerminal::Fn(
							self, &Parameter,
						)
						.await;
					},

					"terminal.sendText" | "terminal.show" | "terminal.hide"
					| "terminal.dispose" => {
						Vine::Server::Notification::Terminal::TerminalLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"terminal.resize" => {
						// Reuse the typed ResizeTerminal handler; it only reads
						// the shared environment.
						let Service =
							crate::RPC::CocoonService::Struct::new(
								self.RunTime.Environment.clone(),
							);

						crate::RPC::CocoonService::Protocol::GenericNotification::TerminalResize::Fn(
							&Service, &Parameter,
						)
						.await;
					},

					"tree.refresh" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://tree-view/refresh",

							&Parameter,

							"grpc",

							"[Tree] refresh",
						);
					},

					"terminal.envCollection.replace"
					| "terminal.envCollection.append"
					| "terminal.envCollection.prepend"
					| "terminal.envCollection.delete"
					| "terminal.envCollection.clear"
					| "terminal.envCollection.setPersistent"
					| "terminal.envCollection.setDescription" => {
			crate::Vine::Server::Notification::TerminalEnvironmentCollection::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"window.createTextEditorDecorationType"
					| "window.disposeTextEditorDecorationType" => {
						Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"window.setTextEditorDecorations" => {
						Vine::Server::Notification::Decoration::SetTextEditorDecorations::Fn(
							self, &Parameter,
						)
						.await;
					},

					"window.applyTextEdits" => {
						Vine::Server::Notification::Decoration::ApplyTextEdits::Fn(
							self, &Parameter,
						)
						.await;
					},

					"debug.addBreakpoints"
					| "debug.removeBreakpoints"
					| "debug.consoleAppend" => {
						Vine::Server::Notification::Misc::DebugLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"debug.dap-message" | "debug.breakpointsChanged"
					| "debug.sessionStart" | "debug.sessionEnd" | "debug.start"
					| "debug.stop" | "debug.register" => {
						Vine::Server::Notification::Misc::DebugLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"statusBar.update" | "statusBar.dispose" => {
						Vine::Server::Notification::StatusBar::StatusBarLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"statusBar.create" | "statusBar.set-entry"
					| "statusBar.dispose-entry" | "statusBar.set-message"
					| "statusBar.dispose-message" => {
						Vine::Server::Notification::StatusBar::StatusBarLifecycle::Fn(
							self,

							&MethodName,

							&Parameter,
						)
						.await;
					},

					"statusBar.message" => {
						Vine::Server::Notification::StatusBar::StatusBarMessage::Fn(
							self, &Parameter,
						)
						.await;
					},

					"window.showMessage" => {
						Vine::Server::Notification::Misc::WindowShowMessage::Fn(
							self, &Parameter,
						)
						.await;
					},

					Store::Foundation::Vocabulary::Mechanism::Register_Command => {
						Vine::Server::Notification::Command::RegisterCommand::Fn(
							self, &Parameter,
						)
						.await;
					},

					"unregisterCommand" => {
						Vine::Server::Notification::Command::UnregisterCommand::Fn(
							self, &Parameter,
						)
						.await;
					},

					"unregister_authentication_provider" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"authentication",
						);
					},

					"unregister_debug_adapter" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"debug_adapter",
						);
					},

					"unregister_debug_configuration_provider" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"debug_configuration",
						);
					},

					"unregister_external_uri_opener" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"external_uri_opener",
						);
					},

					"unregister_remote_authority_resolver" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"remote_authority_resolver",
						);
					},

					"unregister_task_provider" => {
						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self, &Parameter, "task",
						);

						// Remove the real extHost task provider handle from the
						// task registry as well as the generic ProviderRegistration
						// entry handled above.
						let Handle = Parameter
							.get("handle")
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0) as u32;

						if Handle != 0 {
							#[cfg(not(feature = "ReactorTasks"))]
							self.RunTime
								.Environment
								.ApplicationState
								.Feature
								.Tasks
								.UnregisterProvider(Handle);

							#[cfg(feature = "ReactorTasks")]
							self.RunTime
								.Environment
								.ApplicationState
								.Feature
								.Tasks
								.UnregisterProvider(Handle)
								.await;
						}
					},

					"unregister_file_system_provider" => {
						// Remove the scheme from the shared provider registry so
						// later `fs.*`/`FileSystem.*` calls on it fail with the
						// unsupported-scheme error instead of reaching a disposed
						// provider. The legacy payload may name only the scheme,
						// so the handle from the removed entry is used to prune
						// the language-provider map too.
						let Removed =
							crate::Environment::FileSystemProvider::Registry::Parameters::UnregisterFromParams::Fn(
								&Parameter,
							);

						if let Some(Registration) = &Removed {
							#[cfg(not(feature = "ReactorExtensionState"))]
							self.RunTime
								.Environment
								.ApplicationState
								.Extension
								.ProviderRegistration
								.UnregisterProvider(Registration.Handle as u32);

							#[cfg(feature = "ReactorExtensionState")]
							self.RunTime
								.Environment
								.ApplicationState
								.Extension
								.ProviderRegistration
								.UnregisterProvider(Registration.Handle as u32)
								.await;
						}

						dev_log!(
							"provider-register",

							"[ProviderUnregister] file_system scheme={} removed={}",

							M!(Parameter |> Key("scheme") |> Texted |> Or("")),

							Removed.is_some()
						);

						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"file_system",
						);
					},

					"unregister_scm_provider" => {
						Vine::Server::Notification::SCM::UnregisterSCMProvider::Fn(
							self, &Parameter,
						)
						.await;
					},

					"unregister_uri_handler" => {
						dev_log!(
							"provider-register",

							"[ProviderUnregister] uri_handler scheme={}",

							M!(Parameter |> Key("scheme") |> Texted |> Or(""))
						);

						Vine::Server::Notification::Support::UnregisterByHandle::Fn(
							self,

							&Parameter,

							"uri_handler",
						);
					},

					"update_scm_group" => {
						Vine::Server::Notification::SCM::UpdateSCMGroup::Fn(
							self, &Parameter,
						)
						.await;
					},

					"register_scm_provider" => {
						Vine::Server::Notification::SCM::RegisterSCMProvider::Fn(
							self, &Parameter,
						)
						.await;
					},

					"register_scm_resource_group" => {
						Vine::Server::Notification::SCM::RegisterSCMResourceGroup::Fn(
							self, &Parameter,
						)
						.await;
					},

					"progress.update" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://notification/progress-update",

							&Parameter,

							"grpc",

							"[Progress] update",
						);
					},

					"progress.complete" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://progress/complete",

							&Parameter,

							"grpc",

							"[Progress] complete",
						);
					},

					"setStatusBarText" => {
						Vine::Server::Notification::StatusBar::SetStatusBarText::Fn(
							self, &Parameter,
						)
						.await;
					},

					"disposeStatusBarItem" => {
						Vine::Server::Notification::StatusBar::DisposeStatusBarItem::Fn(
							self, &Parameter,
						)
						.await;
					},

					"tests.controller_created" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://tests/controller-created",

							&Parameter,

							"grpc",

							"[Tests] controller created",
						);
					},

					"tests.run_started" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://tests/run-started",

							&Parameter,

							"grpc",

							"[Tests] run started",
						);
					},

					"tests.run_ended" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://tests/run-ended",

							&Parameter,

							"grpc",

							"[Tests] run ended",
						);
					},

					"tests.result" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://tests/result",

							&Parameter,

							"grpc",

							"[Tests] result",
						);
					},

					"output.create" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/create",

							&Parameter,

							"grpc",

							"[Output] create",
						);
					},

					"output.append" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/append",

							&Parameter,

							"grpc",

							"[Output] append",
						);
					},

					"output.appendLine" => {
						Vine::Server::Notification::Output::OutputAppendLine::Fn(
							self, &Parameter,
						)
						.await;
					},

					"output.clear" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/clear",

							&Parameter,

							"grpc",

							"[Output] clear",
						);
					},

					"output.show" | "output.reveal" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/show",

							&Parameter,

							"grpc",

							"[Output] show",
						);
					},

					"output.dispose" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/dispose",

							&Parameter,

							"grpc",

							"[Output] dispose",
						);
					},

					"output.replace" => {
						Vine::Server::Notification::Output::OutputReplace::Fn(
							self, &Parameter,
						)
						.await;
					},

					"output.coalesce" => {
						// Coalescence replaces the channel buffer with new content
						// (similar to replace but may batch multiple replace
						// operations)
						Vine::Server::Notification::Output::OutputChannelReplace::Fn(
							self, &Parameter,
						)
						.await;
					},

					"outputChannel.create" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/create",

							&Parameter,

							"output-verbose",

							"[OutputChannel] create",
						);
					},

					"outputChannel.append" => {
						Vine::Server::Notification::Output::OutputChannelAppend::Fn(
							self, &Parameter,
						)
						.await;
					},

					"outputChannel.clear" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/clear",

							&Parameter,

							"grpc",

							"[OutputChannel] clear",
						);
					},

					"outputChannel.replace" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/replace",

							&Parameter,

							"grpc",

							"[OutputChannel] replace",
						);
					},

					"outputChannel.show" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/show",

							&Parameter,

							"grpc",

							"[OutputChannel] show",
						);
					},

					"outputChannel.hide" => {
						#[cfg(not(feature = "ReactorOutput"))]
						crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputHide::Fn(
							Parameter.clone(),

							self.RunTime.Environment.as_ref(),
						);

						#[cfg(feature = "ReactorOutput")]
						crate::RPC::CocoonService::Protocol::GenericNotification::SkyEmit::Output::OutputHide::Fn(
							Parameter.clone(),

							self.RunTime.Environment.as_ref(),
						)
						.await;
					},

					"outputChannel.dispose" => {
						Vine::Server::Notification::Support::RelayToSky::Fn(
							self,

							"sky://output/dispose",

							&Parameter,

							"grpc",

							"[OutputChannel] dispose",
						);
					},

					"webview.postMessage" => {
						Vine::Server::Notification::Webview::WebviewPostMessage::Fn(
							self, &Parameter,
						)
						.await;
					},

					"webview.dispose" => {
						Vine::Server::Notification::Webview::WebviewDispose::Fn(
							self, &Parameter,
						)
						.await;
					},

					"set_language_configuration" => {
						Vine::Server::Notification::Language::SetLanguageConfiguration::Fn(
							self, &Parameter,
						)
						.await;
					},

					"openExternal" => {
						Vine::Server::Notification::Misc::OpenExternal::Fn(
							self, &Parameter,
						)
						.await;
					},

					"security.incident" => {
						Vine::Server::Notification::Misc::SecurityIncident::Fn(
							self, &Parameter,
						)
						.await;
					},

					"register_file_system_provider" => {
						// Record the scheme → handle entry in the shared provider
						// registry so non-`file` `fs.*`/`FileSystem.*` calls and
						// custom-scheme document opens resolve the extension host
						// provider. The language-feature map below only tracks the
						// handle and does not drive the file-system bridge.
						match crate::Environment::FileSystemProvider::Registry::Parameters::RegisterFromParams::Fn(
							&Parameter,
						) {
							Ok(Registration) => {
								dev_log!(
									"provider-register",

									"[FileSystemProvider] registered scheme='{}' \
									 handle={} from legacy notification",
									Registration.Scheme,

									Registration.Handle
								);
							},

							Err(Reason) => {
								dev_log!(
									"provider-register",

									"warn: [FileSystemProvider] legacy notification \
									 registration failed: {}",
									Reason
								);
							},
						}

						// When an extension registers a file-system provider for a
						// virtual scheme, fire `onFileSystem:{scheme}` activation so
						// extensions that declare `"activationEvents":
						// ["onFileSystem:xyz"]` in their manifest are
						// activated. The provider itself is registered
						// through the same RegisterLanguageProvider path
						// as all other providers, so handle/registry state is kept.
						let Scheme = M!(Parameter |> Key("scheme") |> Texted |> Or(""));

						if !Scheme.is_empty() {
							let ActivationEvent = format!("onFileSystem:{}", Scheme);

							dev_log!(
								"provider-register",

								"[FileSystemProvider] scheme={} → firing \
								 $activateByEvent({})",
								Scheme,

								ActivationEvent
							);

							let ActivationPayload = serde_json::json!({
								"activationEvent": ActivationEvent
							});

							#[cfg(feature = "ReactorBestEffort")]
							crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
								"cocoon-main",

								"$activateByEvent",

								ActivationPayload,
							);

							#[cfg(not(feature = "ReactorBestEffort"))]
							let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
								"cocoon-main".to_string(),

								"$activateByEvent".to_string(),

								ActivationPayload,
							)
							.await;
						}

						// Also register the provider via the standard language-feature
						// registry so handle tracking works.
						let Recognised =
							Vine::Server::Notification::Language::RegisterLanguageProvider::Fn(
								self,

								&MethodName,

								&Parameter,
							)
							.await;

						if !Recognised {
							dev_log!(
								"grpc",

								"warn: [register] file_system provider registered but \
								 not in language-feature map"
							);
						}
					},

					"register_authentication_provider"
					| "register_call_hierarchy_provider"
					| "register_code_actions_provider"
					| "register_code_lens_provider"
					| "register_color_provider"
					| "register_completion_item_provider"
					| "register_debug_adapter"
					| "register_debug_configuration_provider"
					| "register_declaration_provider"
					| "register_definition_provider"
					| "register_document_drop_edit_provider"
					| "register_document_formatting_provider"
					| "register_document_highlight_provider"
					| "register_document_link_provider"
					| "register_document_paste_edit_provider"
					| "register_document_range_formatting_provider"
					| "register_document_symbol_provider"
					| "register_evaluatable_expression_provider"
					| "register_external_uri_opener"
					| "register_file_decoration_provider"
					| "register_folding_range_provider"
					| "register_hover_provider"
					| "register_implementation_provider"
					| "register_inlay_hints_provider"
					| "register_inline_completion_item_provider"
					| "register_inline_completion_provider"
					| "register_inline_edit_provider"
					| "register_inline_values_provider"
					| "register_linked_editing_range_provider"
					| "register_mapped_edits_provider"
					| "register_multi_document_highlight_provider"
					| "register_notebook_content_provider"
					| "register_notebook_serializer"
					| "register_on_type_formatting_provider"
					| "register_reference_provider"
					| "register_remote_authority_resolver"
					| "register_rename_provider"
					| "register_resource_label_formatter"
					| "register_selection_range_provider"
					| "register_semantic_tokens_provider"
					| "register_signature_help_provider"
					| "register_task_provider"
					| "register_terminal_link_provider"
					| "register_terminal_profile_provider"
					| "register_text_document_content_provider"
					| "register_type_definition_provider"
					| "register_type_hierarchy_provider"
					| "register_uri_handler"
					| "register_tree_view_provider"
					| "register_document_range_semantic_tokens_provider"
					| "register_new_symbol_names_provider"
					| "register_structural_diff_provider"
					| "register_work_space_symbol_provider" => {
						let Recognised =
							Vine::Server::Notification::Language::RegisterLanguageProvider::Fn(
								self,

								&MethodName,

								&Parameter,
							)
							.await;

						if !Recognised {
							dev_log!(
								"grpc",

								"warn: [register] unroutable provider type '{}' - \
								 returning false",
								MethodName
							);
						}
					},

					"markers.change" | "language.markers.change" => {
						let Owner = M!(Parameter |> Key("owner") |> Texted |> Or("unknown") |> Genic);

						let Entries = M!(Parameter
							|> Key("entries")
							|> Clone
							|> Or(serde_json::json!([])));

						use Common::{
							Diagnostic,
							Diagnostic::Manager::Trait as _,
						};

						let _ = self
							.RunTime
							.Environment
							.SetDiagnostics(Owner, Entries)
							.await;
					},

					"languageClient.status" | "languageServer.status" => {
						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&self.ApplicationHandle,

							"sky://language/server-status",

							Parameter.clone(),
						);
					},

					"extension.activating" => {
						let ExtID =
							M!(Parameter |> Key("id") |> Texted |> Or("unknown"));

						dev_log!(
							"extensions",

							"[Vine] extension.activating: {}",

							ExtID
						);
					},

					"task.completed" | "tasks.completed" => {
						let TaskID = M!(Parameter |> Key("id") |> Numbered |> Or(0));

						// Remove from active executions; the run is finished.
						#[cfg(not(feature = "ReactorTasks"))]
						self.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Remove(TaskID);

						#[cfg(feature = "ReactorTasks")]
						self.RunTime
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Remove(TaskID)
							.await;

						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&self.ApplicationHandle,

							"sky://task/completed",

							Parameter.clone(),
						);
					},

					"debug.session.stopped" | "debug.stopped" => {
						let SessionID = M!(Parameter |> Key("sessionId") |> Texted |> Or("") |> Genic);

						if !SessionID.is_empty() {
							#[cfg(not(feature = "ReactorDebug"))]
							self.RunTime
								.Environment
								.ApplicationState
								.Feature
								.Debug
								.UnregisterDebugSession(&SessionID);

							#[cfg(feature = "ReactorDebug")]
							self.RunTime
								.Environment
								.ApplicationState
								.Feature
								.Debug
								.UnregisterDebugSession(&SessionID)
								.await;
						}

						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&self.ApplicationHandle,

							"sky://debug/stopped",

							Parameter.clone(),
						);
					},
				},

				Fallback: {
					// MainContext-style methods (`$onDid*`, `$accept*`, `$update*`,
					// `$set*`, `$show*`, `$hide*`, `$dispose*`, `$register*`,
					// `$unregister*`, `$provide*`, ...) normally arrive as Relay
					// requests through `ProcessMountainRequest`, but a bridge may
					// send the same spelling fire-and-forget on this notification
					// channel. Reuse the shared Track request dispatcher for any
					// method a real domain claims (exact spelling first, then the
					// `$`-stripped Relay spelling) so those notifications reach the
					// same providers and Sky channels instead of being dropped.
					let StrippedMethod =
						MethodName.strip_prefix('$').unwrap_or(MethodName.as_str());

					let RoutableMethod = if crate::EffectClaims::Domain(
						MethodName.as_str(),
					)
					.is_some()

					{
						Some(MethodName.as_str())
					} else if crate::EffectClaims::Domain(StrippedMethod).is_some()

					{
						Some(StrippedMethod)
					} else {
						None
					};

					if let Some(Routable) = RoutableMethod {
		match Track::SideCarRequest::Fn(
							self.ApplicationHandle.clone(),

							self.RunTime.clone(),

							"cocoon-main",

							Routable.to_string(),

							Parameter.clone(),
						)
						.await
						{
							Ok(_) => {
								dev_log!(
									"grpc-verbose",

									"[MountainVinegRPCService] Notification handled \
									 by Track: '{}' as '{}'",
									MethodName,

									Routable
								);

								return Ok(Response::new(Empty {}));
							},

							Err(Error) => {
								dev_log!(
									"grpc",

									"warn: [MountainVinegRPCService] Notification \
									 Track dispatch failed for '{}': {}",
									MethodName,

									Error
								);
							},
						}
					}

					dev_log!(
						"grpc",

						"[MountainVinegRPCService] Cocoon notification: {}",

						MethodName
					);

					let PayloadPreview = if NotificationData.parameter.len() <= 160
					{
						String::from_utf8_lossy(&NotificationData.parameter)
							.into_owned()
					} else {
						let Slice = &NotificationData.parameter[..160];

						format!("{}...", String::from_utf8_lossy(Slice))
					};

					dev_log!(
						"notif-drop",

						"[NotifDrop] method={} payload_bytes={} preview={:?} \
						 (falls through to cocoon:{} event)",
						MethodName,

						NotificationData.parameter.len(),

						PayloadPreview,

						MethodName
					);

					let SanitizedMethod:String = MethodName
						.chars()
						.map(|C| {
							match C {
								'a'..='z'
								| 'A'..='Z'
								| '0'..='9'
								| '-'
								| '/'
								| ':'
								| '_' => C,
								'.' => '/',
								_ => '-',
							}
						})
						.collect();

					let EventName = format!("cocoon:{}", SanitizedMethod);

					match crate::Transport::RendererAdapter::Operations::EmitOn::Fn(
						&self.ApplicationHandle,

						&EventName,

						Parameter,
					) {
						Err(Error) => {
							dev_log!(
								"grpc",

								"warn: [MountainVinegRPCService] Failed to emit \
								 {}: {}",
								EventName,

								Error
							);
						},

						Ok(_) => {},
					}
				},
			}

		Ok(Response::new(Empty {}))
	}

	/// Cancels an in-flight operation by firing its registered token.
	async fn cancel_operation(
		&self,

		request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		let cancel_request = request.into_inner();

		let RequestIdentifierToCancel =
			cancel_request.request_identifier_to_cancel;

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] Received CancelOperation request for \
			 RequestID: {}",
			RequestIdentifierToCancel
		);

		match self.ActiveOperations.get_cloned(&RequestIdentifierToCancel) {
			Some(token) => {
				token.cancel();

				self.ActiveOperations.remove(&RequestIdentifierToCancel);

				dev_log!(
					"grpc",
					"[MountainVinegRPCService] Successfully initiated \
					 cancellation for operation {}",
					RequestIdentifierToCancel
				);

				Ok(Response::new(Empty {}))
			},

			None => {
				dev_log!(
					"grpc",
					"warn: [MountainVinegRPCService] Cannot cancel operation \
					 {}: operation not found (may have already completed)",
					RequestIdentifierToCancel
				);

				Ok(Response::new(Empty {}))
			},
		}
	}
}

use serde_json::{Value, json};
use tonic::{Request, Response, Status};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	RPCError,
	mountain_service_server::MountainService,
};

use super::super::{super::SpawnCocoonChannelReadPump, Struct};
use crate::{Track, dev_log};
