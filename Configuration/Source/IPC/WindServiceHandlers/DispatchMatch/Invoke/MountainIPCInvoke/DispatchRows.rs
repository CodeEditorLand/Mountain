//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DispatchRows: Wind IPC dispatch rows
//!
//! ## Contract
//!
//! - `HighFrequencyAck(&ApplicationHandle, command, Arguments) ->
//!   Option<Result<Value, String>>`: acknowledges the high-frequency no-op
//!   commands (logger, storage events, menubar update) without Echo scheduler
//!   submission; `None` falls through to the main dispatch table.
//! - `Fn(RunTime, ApplicationHandle, command, Arguments, DispatchObservationToken)
//!   -> Result<Value, String>`: routes one decoded Wind IPC command through the
//!   `Compositional::Trigger!` rows, with tier gates forwarding families to
//!   Cocoon, the opt-in Reactor coverage fallback and the unknown-command
//!   `TierIPC` deferral fallback.
//! - Both `Trigger!` tables stay in this single file, in the original source
//!   order, because the Maintain dispatch/ARRT extractors
//!   (`DeriveHandler::Handler::Extract::Record::Dispatch::Pins` and
//!   `CodegenSync::Sync::Vocabulary::WireOwner`) parse one dispatcher source
//!   and map handler modules to exact wires; splitting them across files would
//!   drop rows until those owners read multiple sources.
//!
//! ## Limits
//!
//! - High-frequency commands and tier-gated/unknown wires keep the exact
//!   priority order of the original single-file dispatcher.
//! - Does not submit, register or emit; scheduling, cancellation admission and
//!   the tail OTLP span stay in `Fn::Fn`.

pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) async fn HighFrequencyAck(
	ApplicationHandle: &AppHandle,

	command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	Compositional::Trigger! {
			Match: command,

			Rows: {

			// Logger: forward error/warn/critical to dev_log; drop the rest.
			// `logger:log` (info/debug/trace) fires thousands of times per boot
			// from VS Code console.* calls - we gate those to `vscode-log`
			// which is opt-in. Errors and warnings are always surfaced.
			Store::Foundation::Vocabulary::IPC::Logger::Error::Const | Store::Foundation::Vocabulary::IPC::Logger::Critical::Const => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[ERROR] {}", Message),

					true => {},
				}

				return Some(Discard::Ack::Fn(Reason::New("Logger:Forwarded")));
				},

				Store::Foundation::Vocabulary::IPC::Logger::Warn::Const => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[WARN] {}", Message),

					true => {},
				}

				return Some(Discard::Ack::Fn(Reason::New("Logger:Forwarded")));
			},

			// Logger message methods (hot path: every console.* becomes one
			// IPC call): forward to `vscode-log` at the matching level.
			Store::Foundation::Vocabulary::IPC::Logger::Log::Const | Store::Foundation::Vocabulary::IPC::Logger::Info::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Debug::Const | Store::Foundation::Vocabulary::IPC::Logger::Trace::Const => {
				let Level = command.trim_start_matches("logger:");

				let Message = LoggerMessage(Arguments);

				if !Message.is_empty() {
					match Level {
						"debug" => dev_log!("vscode-log", "[DEBUG] {}", Message),

						"trace" => dev_log!("vscode-log", "[TRACE] {}", Message),

						_ => dev_log!("vscode-log", "{}", Message),
					}
				}

				return Some(Discard::Ack::Fn(Reason::New("Logger:Forwarded")));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Flush::Const => {
				log::logger().flush();

				return Some(Discard::Ack::Fn(Reason::New("Logger:Flushed")));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Set_Level::Const => {
				let mut Level =
					Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

				let mut Resource = Value::Null;

				if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
					if let Some(ScopedLevel) =
						Arguments.get(1).and_then(|Each| Each.as_u64())

					{
						Level = ScopedLevel;

						Resource = Arguments.first().cloned().unwrap_or(Value::Null);
					}
				}

				log::set_max_level(match Level {
					0 => log::LevelFilter::Off,

					1 => log::LevelFilter::Trace,

					2 => log::LevelFilter::Debug,

					3 => log::LevelFilter::Info,

					4 => log::LevelFilter::Warn,

					5 => log::LevelFilter::Error,

					_ => log::LevelFilter::Info,
				});

				let Payload = if Resource.is_null() {
					json!([Level])
				} else {
					json!([Level, Resource])
				};

				// Forward the workbench level to the extension host even on
				// the high-frequency path so `LogOutputChannel.logLevel` /
				// `onDidChangeLogLevel` track it.
				NotifyCocoon!(
					"cocoon-main".to_string(),

					"ExtHostLoggerService$setLogLevel".to_string(),

					Payload
				);

				return Some(Discard::Ack::Fn(Reason::New("Logger:LevelApplied")));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Create_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Register_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Log::Register_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Log::Create_Logger::Const => {
	LoggerRegistry::Table::RegisterFromArguments::Fn(Arguments);

				return Some(Discard::Ack::Fn(Reason::New("Logger:Registered")));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Deregister_Logger::Const => {
	LoggerRegistry::Table::DeregisterFromArguments::Fn(Arguments);

				return Some(Discard::Ack::Fn(Reason::New("Logger:Deregistered")));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Get_Registered_Loggers::Const => {
	return Some(Ok(json!(LoggerRegistry::Table::List::Fn())));
			},

			Store::Foundation::Vocabulary::IPC::Logger::Set_Visibility::Const => {
	LoggerRegistry::View::SetVisibilityFromArguments::Fn(Arguments);

				return Some(Discard::Ack::Fn(Reason::New("Logger:VisibilityApplied")));
			},

			// Storage event Null-acks (storage:optimize and storage:isUsed
			// excluded - they must flush pending writes and answer the
			// caller's path query). Tier-guarded: under `TierStorage=Node`
			// the storage backing lives in Cocoon, so the family gate
			// forwards the event instead of swallowing it. The command
			// registry, configuration and workspace change notifications and
			// `storage:close` are typed Disabled rows checked below.
			Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items::Const | Store::Foundation::Vocabulary::IPC::Storage::Log_Storage::Const
				if !FamilyRoutesToNode("storage") => {

				// Emit `sky://storage/changed` so Wind's listen() bridge
				// receives storage events for reactive consumers.
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				return Some(Discard::Ack::Fn(Reason::New("Storage:EventAck")));
			},

			// Menubar: `menubar:updateMenubar` carries the workbench menu
			// template (windowId, menuData). The native application menu owner
			// parses it, records the newest template and debounces the OS menu
			// rebuild; a malformed template or a variant without the menu owner
			// is refused as an error instead of a silent acknowledgement.
			Store::Foundation::Vocabulary::IPC::Menubar::Update_Menubar::Const => {
				return Some(match crate::Binary::Build::Support::AppMenu::Update::Fn(
					ApplicationHandle,

					Arguments,
				) {
					Ok(_) => Discard::Ack::Fn(Reason::New("Menubar:Applied")),

					Err(Error) => Err(Error),
				});
			},

			},

			Fallback: None, // no high-frequency acknowledgement matched
		}
}

/// Dispatches one decoded IPC invocation through the `Compositional::Trigger!`
/// rows and returns the handler result.
///
/// Kept in the same file as `HighFrequencyAck` because the Maintain dispatch
/// and ARRT extractors parse both `Trigger!` tables from this one dispatcher
/// source in source order. `call!` is defined inside this function so macro
/// hygiene resolves `RunTime`, `ApplicationHandle` and `command` from this
/// scope.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	ApplicationHandle: AppHandle,

	command: String,

	Arguments: Vec<Value>,

	#[cfg(all(feature = "ReactorObservation", feature = "ReactorCoverage"))]
	DispatchObservationToken: Arc<crate::IPC::ReactorObservation::Invocation::Token>,
) -> Result<Value, String> {
	// Defined here (not at module level) so macro hygiene resolves
	// `RunTime`, `ApplicationHandle`, and `command` from this scope.
	macro_rules! call {
		(rt, $tag:literal, $Fn:path, $Arguments:ident) => {{
			dev_log!($tag, "{}", command);

			$Fn(RunTime.clone(), $Arguments).await
		}};

		(rt, $tag:literal, $Fn:path) => {{
			dev_log!($tag, "{}", command);

			$Fn(RunTime.clone()).await
		}};

		(rt, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
			dev_log!($tag, "{}", $msg);

			$Fn(RunTime.clone(), $Arguments).await
		}};

		(rt, $tag:literal, $msg:expr, $Fn:path) => {{
			dev_log!($tag, "{}", $msg);

			$Fn(RunTime.clone()).await
		}};

		(app, $tag:literal, $Fn:path, $Arguments:ident) => {{
			dev_log!($tag, "{}", command);

			$Fn(ApplicationHandle.clone(), $Arguments).await
		}};

		(app, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
			dev_log!($tag, "{}", $msg);

			$Fn(ApplicationHandle.clone(), $Arguments).await
		}};

		(app, $tag:literal, $msg:expr, $Fn:path) => {{
			dev_log!($tag, "{}", $msg);

			$Fn(ApplicationHandle.clone()).await
		}};
	}

	Compositional::Trigger! {
			Match: command.as_str(),


			Rows: {
			// Cocoon bridge. Wind's Node-tier channel calls and Sky's
			// `cocoon:notify` / `cocoon:request` messages travel through
			// `MountainIPCInvoke`; the handlers already own the gRPC relay.
			Common::IPC::Channel::Wire::CocoonNotify => {
				Cocoon::Notify::Fn(Arguments).await
			},

			Common::IPC::Channel::Wire::CocoonRequest => {
				Cocoon::Request::Fn(Arguments).await
			},

			// Electron's main storage `getValue` (mapped onto the workspace
			// storage reader). The browser-view wires have typed Disabled rows.
			// Native MCP discovery environment: VS Code's
			// `NativeMCPDiscoveryHelper:load` feeds the discovery adapters
			// (homedir/platform/config dirs). Returning a partial object made
			// `URI.revive(undefined)` throw in `getFilePath`.
			"NativeMcpDiscoveryHelper:load" => {
				let Home = Hosted::Environment::Read::String("HOME")
					.or_else(|| Hosted::Environment::Read::String("USERPROFILE"))
					.unwrap_or_default();

				let Platform = if Hosted::Platform::Is_MacOS::Const {
					1
				} else if Hosted::Platform::Is_Windows::Const {
					3
				} else {
					2
				};

				Ok(json!({
					"platform": Platform,
					"homedir": { "scheme": "file", "path": Home },
				}))
			},

			"storage:getValue" => {
				let Key = Arguments
					.first()
					.and_then(|Each| Each.get("key"))
					.and_then(|Each| Each.as_str())
					.map(str::to_owned);

				match Key {
					Some(Key) => {
						StorageGet(RunTime.clone(), vec![Value::String(Key)]).await
					},

					None => Discard::Ack::Fn(Reason::New("Storage:GetValue:MissingKey")),
				}
			},

			// =============================================================
			// Tier gates - one prefix guard per subsystem family, evaluated
			// BEFORE any Mountain-native arm so `Tier<Family>=Node` cleanly
			// reroutes the whole family to Cocoon. The capability decision
			// (default tier, strategy, gate kind) lives once in
			// `FeatureCore::Registry::CAPABILITIES`; `ResolveRouteTier`
			// resolves runtime env -> baked profile snapshot -> generated
			// FeatureCore capability default. `FeatureCore::Validate` checks
			// that every `TierGate::Routed` capability has exactly one
			// `FamilyRoutesToNode("<prefix>")` gate here and no other gate
			// exists. `NodeDeferred` keeps the Mountain arms and lets
			// unimplemented family members defer to Cocoon via the
			// unknown-command catch-all. The storage and git gates live with
			// their family arms (predate this block); same semantics. Guard
			// cost is one short `starts_with` per family per call -
			// nanoseconds, even on the file:* hot path.
			// =============================================================
			_ if (command.starts_with("terminal:")
				|| command.starts_with("localPty:"))

				&& FamilyRoutesToNode("terminal") =>
			{
				forward_to_cocoon!("terminal", command, Arguments)
			},

			_ if command.starts_with("output:")

				&& FamilyRoutesToNode("output") =>
			{
				forward_to_cocoon!("output", command, Arguments)
			},

			_ if command.starts_with("search:")

				&& FamilyRoutesToNode("search") =>
			{
				forward_to_cocoon!("search", command, Arguments)
			},

			_ if (command.starts_with("tree:")
				|| command.starts_with("tree."))

				&& FamilyRoutesToNode("tree") =>
			{
				forward_to_cocoon!("tree", command, Arguments)
			},

			// `file:*` has its own gate (`TierFileSystem`) - routing raw file
			// I/O to Cocoon would break disk access since Cocoon has no
			// disk provider. Keep `model:` / `textFile:` under `TierModel`.
			_ if command.starts_with("file:")

				&& FamilyRoutesToNode("file") =>
			{
				forward_to_cocoon!("file", command, Arguments)
			},

			_ if (command.starts_with("model:")
				|| command.starts_with("textFile:"))

				&& FamilyRoutesToNode("model") =>
			{
				forward_to_cocoon!("model", command, Arguments)
			},

			_ if (command.starts_with("language:")
				|| command.starts_with("languages:"))

				&& FamilyRoutesToNode("language") =>
			{
				forward_to_cocoon!("language", command, Arguments)
			},

			_ if (command.starts_with("debug:")
				|| command.starts_with("extensionhostdebugservice:")
				|| command.starts_with("extensionHostStarter:"))

				&& FamilyRoutesToNode("debug") =>
			{
				forward_to_cocoon!("debug", command, Arguments)
			},

			_ if command.starts_with("tasks:") || command.starts_with("tasks.") =>
			{
				forward_to_cocoon!("tasks", command, Arguments)
			},

			_ if command.starts_with("encryption:")

				&& FamilyRoutesToNode("encryption") =>
			{
				forward_to_cocoon!("encryption", command, Arguments)
			},

			_ if command.starts_with("storage:")

				&& FamilyRoutesToNode("storage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			_ if command.starts_with("git:")

				&& FamilyRoutesToNode("git") =>
			{
				forward_to_cocoon!("scm", command, Arguments)
			},

			// Configuration commands (`configuration:*` and
			// `workbench:getConfiguration`) are routed by the single
			// `Configuration::Router::route::Fn` guard arm below; the
			// `VSCodeAPI/workspace/getConfiguration` tile owns the key
			// decision inside `Configuration/Get` and `Configuration/Workbench`.

			// Logger commands - all logger:* are high-frequency and handled in
			// the fast-path short-circuit above. These Echo arms are only
			// reached if `IsHighFrequencyCommand` detection changes; they
			// provide the same dev_log output as the fast-path for safety.
			Store::Foundation::Vocabulary::IPC::Logger::Log::Const | Store::Foundation::Vocabulary::IPC::Logger::Warn::Const | Store::Foundation::Vocabulary::IPC::Logger::Error::Const | Store::Foundation::Vocabulary::IPC::Logger::Info::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Debug::Const | Store::Foundation::Vocabulary::IPC::Logger::Trace::Const => {
				let Level = command.trim_start_matches("logger:");

				let Message = match Arguments.len() >= 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(1)
							.filter_map(|V| {
								V.as_str()
									.map(str::to_owned)
									.or_else(|| serde_json::to_string(V).ok())
							})
							.collect();

						Tail.join(" ")
					},

					false => {
						M!(Arguments
							.first()
							.and_then(|V| V.as_str().map(str::to_owned))
							|> Default)
					},
				};

				match Message.is_empty() {
					false => {
						match Level {
							"error" | "critical" => {
								dev_log!("vscode-log", "[ERROR] {}", Message)
							},

							"warn" => {
								dev_log!("vscode-log", "[WARN] {}", Message)
							},

							_ => dev_log!("vscode-log", "{}", Message),
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Logger:Forwarded"))
			},

			// `logger:flush`, `logger:setLevel`, `logger:createLogger`,
			// `logger:registerLogger`, `logger:deregisterLogger` and
			// `logger:setVisibility` are handled by the high-frequency fast
			// path above; no ack-only fallback arm exists here.

			// `logger:getLevel` - VS Code expects its LogLevel enum:
			// Off=0, Trace=1, Debug=2, Info=3, Warning=4, Error=5 (the
			// `log` crate's LevelFilter numbering is different, so map).
			Store::Foundation::Vocabulary::IPC::Logger::Get_Level::Const => {
				let Level = match log::max_level() {
					log::LevelFilter::Off => 0,

					log::LevelFilter::Trace => 1,

					log::LevelFilter::Debug => 2,

					log::LevelFilter::Info => 3,

					log::LevelFilter::Warn => 4,

					log::LevelFilter::Error => 5,
				};

				Ok(json!(Level))
			},

			// `logger:setLogLevel(level)` - apply the workbench's LogLevel
			// enum to the runtime log filter and forward it to the extension
			// host's logger service so `LogOutputChannel.logLevel` stays
			// current. The workbench LogLevel enum is Off=0, Trace=1, Debug=2,
			// Info=3, Warning=4, Error=5 - the same numeric values the ext
			// host's `$setLogLevel(logLevel, resource?)` expects.
			"logger:setLogLevel" => {
				let mut Level =
					Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

				let mut Resource = Value::Null;

				// Resource-scoped form `[resource, level]`: the first argument
				// is the logger resource and the second is the level.
				if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
					if let Some(ScopedLevel) =
						Arguments.get(1).and_then(|Each| Each.as_u64())

					{
						Level = ScopedLevel;

						Resource = Arguments.first().cloned().unwrap_or(Value::Null);
					}
				}

				let Filter = match Level {
					0 => log::LevelFilter::Off,

					1 => log::LevelFilter::Trace,

					2 => log::LevelFilter::Debug,

					3 => log::LevelFilter::Info,

					4 => log::LevelFilter::Warn,

					5 => log::LevelFilter::Error,

					_ => log::LevelFilter::Info,
				};

				log::set_max_level(Filter);

				let Payload = if Resource.is_null() {
					json!([Level])
				} else {
					json!([Level, Resource])
				};

				NotifyCocoon!(
					"cocoon-main".to_string(),

					"ExtHostLoggerService$setLogLevel".to_string(),

					Payload
				);

				Discard::Ack::Fn(Reason::New("Logger:LevelApplied"))
			},

			// Return the registered logger resources so the VS Code Output
			// view can iterate the result without crashing on null.
			Store::Foundation::Vocabulary::IPC::Logger::Get_Registered_Loggers::Const => {
		Ok(json!(LoggerRegistry::Table::List::Fn()))
			},

			// File system commands - use native handlers with URI support.
			//
			// The primary names (`file:read`, `file:write`, `file:move`)
			// match Mountain's original dispatch table and are what
			// Wind's Effect-TS layer calls. VS Code's
			// `DiskFileSystemProviderClient` (reached through the
			// binary IPC bridge in Output/IPCRendererShim) uses the
			// stock channel-client method names `readFile`,
			// `writeFile`, `rename`; aliasing them here keeps both
			// rails pointing at the same handler without duplicating
			// logic or introducing a per-caller translation table.
			// `read`/`write` are OVERLOADED: the fd-based stream path
			// (`DiskFileSystemProviderClient.read/write` - behind every
			// editor file open via `readFileStream` and every streamed
			// save) sends a NUMERIC fd as the first argument, while the
			// legacy whole-file form sends a URI/path. Dispatch on the
			// argument shape; routing fd calls into FileReadNative made
			// PathExtraction reject the number and every editor open
			// land in `workbench.editors.errorEditor`.
			Store::Foundation::Vocabulary::IPC::File::Read::Const if Arguments.first().is_some_and(Value::is_number) => {
				FileReadFd(Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Read::Const | Store::Foundation::Vocabulary::IPC::File::Read_File::Const => FileReadNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Write::Const if Arguments.first().is_some_and(Value::is_number) => {
				FileWriteFd(Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Write::Const | Store::Foundation::Vocabulary::IPC::File::Write_File::Const => {
				// Direct settings.json saves from the workbench editor update the
				// file without going through UpdateConfigurationValue; reload and
				// notify extensions when the user settings file changed.
				let Target = Arguments.first().cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileWriteNative(Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File::Stat::Const => FileStatNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Exists::Const => FileExistsNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Delete::Const => {
				FileDeleteNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Copy::Const => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Move::Const | Store::Foundation::Vocabulary::IPC::File::Rename::Const => {
				let Target = Arguments.get(1).cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileRenameNative(RunTime.clone(), Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			// `file:renameFileAtomic` - overwrite-aware atomic rename used by
			// the workbench's disk file-system provider client.
			"file:renameFileAtomic" => {
				let Target = Arguments.get(1).cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileRenameAtomic(RunTime.clone(), Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File::Mkdir::Const => {
				FileMkdirNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Readdir::Const => FileReaddirNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Read_Binary::Const => {
				FileReadBinary(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File::Write_Binary::Const => {
				FileWriteBinary(RunTime.clone(), Arguments).await
			},

			// File watcher channel methods - `DiskFileSystemProvider`
			// opens `watch` / `unwatch` channel calls to receive file
			// events.
			Store::Foundation::Vocabulary::IPC::File::Watch::Const => FileWatch(RunTime.clone(), Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Unwatch::Const => FileUnwatch(RunTime.clone(), Arguments).await,

			// Storage commands. VS Code's
			// `ApplicationStorageDatabaseClient` channel methods are
			// `getItem` / `updateItem` / `optimize` / `close` /
			// `isUsed`; the shorter `storage:get` / `storage:set` are
			// Mountain-native conveniences. All route through the
			// same ApplicationState storage backing.
			//
			// TierStorage gate: `TierStorage=Node` forwards every
			// storage:* call to Cocoon (vscode.ExtensionContext's
			// globalState/workspaceState lives there too). Default
			// is Mountain - ApplicationState in-memory map with the
			// MementoStore (over Hosted::Persistence) crash-safe boot
			// hydration and the debounced disk writer.
			Store::Foundation::Vocabulary::IPC::Storage::Get::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Set::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Get_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Update_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Optimize::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Is_Used::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Close::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Delete::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Keys::Const
			| Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Log_Storage::Const
				if FamilyRoutesToNode("storage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Get::Const => StorageGet(RunTime.clone(), Arguments).await,

			Store::Foundation::Vocabulary::IPC::Storage::Set::Const => StorageSet(RunTime.clone(), Arguments).await,

			// Workbench services poll this on every theme / scope
			// change; suppress the bare banner and rely on the IPC
			// `invoke:`/`done:` summary for volume + latency.
			Store::Foundation::Vocabulary::IPC::Storage::Get_Items::Const => {
				call!(
					rt,

					"storage-verbose",

					Store::Foundation::Vocabulary::IPC::Storage::Get_Items::Const,

					StorageGetItems,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Update_Items::Const => {
				call!(
					rt,

					"storage-verbose",

					Store::Foundation::Vocabulary::IPC::Storage::Update_Items::Const,

					StorageUpdateItems,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap::Const => {
				call!(
					rt,

					"storage-verbose",

					Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap::Const,

					StorageCompareAndSwap,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Optimize::Const => {
				// Flush pending debounced writes for both scopes
				// immediately. VS Code calls this
				// before workspace close and hot-reload to
				// ensure state is fully persisted without waiting for the
				// 100 ms debounce window. The call
				// carries no scope argument, so global
				// and workspace stores flush together - a partial flush
				// could persist one scope while losing
				// in-flight writes to the other.
				dev_log!("storage", "storage:optimize → flush");

				let GlobalPath = Some(
					(*RunTime
						.Environment
						.ApplicationState
						.GlobalMementoPath
						.lock())
					.clone(),
				);

				let WorkSpacePath = (*RunTime
					.Environment
					.ApplicationState
					.WorkSpaceMementoPath
					.lock())
				.clone();

				let GlobalData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetGlobalMemento();

				let WorkSpaceData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetWorkSpaceMemento();

				crate::Environment::Transport::StorageProvider::Debouncer::FlushPendingWrites::Fn(
					GlobalPath,

					WorkSpacePath,

					GlobalData,

					WorkSpaceData,
				)
				.await;

				Discard::Ack::Fn(Reason::New("Storage:Flushed"))
			},

			Store::Foundation::Vocabulary::IPC::Storage::Is_Used::Const => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage::Is_Used::Const);

				StorageIsUsed(RunTime.clone(), Arguments).await
			},

			// `storage:close` is a typed Disabled row (`ClientOwnedDispose`)
			// checked before Echo; under `TierStorage=Node` the family gate arm
			// above forwards it to Cocoon first.
			// Stock VS Code exposes `onDidChangeItem` / `logStorage` as
			// channel events. Mirror the high-frequency path: emit the
			// payload as `sky://storage/changed` so Wind's listen() bridge
			// observes the change, then acknowledge the listen-request.
			Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items::Const | Store::Foundation::Vocabulary::IPC::Storage::Log_Storage::Const => {
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				Discard::Ack::Fn(Reason::New("Storage:EventAck"))
			},

			// Workbench secret storage: one channel over the OS keyring owner
			// (`Common::Secret::Provider::Trait`).
			Store::Foundation::Vocabulary::IPC::Secrets::Workbench::Const => {
				SecretsWorkbench(RunTime.clone(), Arguments).await
			},

			// Environment commands
			Store::Foundation::Vocabulary::IPC::Environment::Get::Const => {
				call!(
					rt,

					"config",

					Store::Foundation::Vocabulary::IPC::Environment::Get::Const,

					EnvironmentGet,

					Arguments
				)
			},

			// `env:asExternalUri` / `env:resolveExternalUri` - VS Code resolves
			// extension-provided URIs through these before opening them
			// externally or embedding them in webviews. VS Code's
			// `URI.revive()` destructures the URI payload: { scheme, authority,
			// path, query, fragment }. Resolve through the shared tunnel/remote
			// resolver so this path agrees with `Window.AsExternalURI` and the
			// generic-request `asExternalUri` provider, and return the shared
			// `Components` shape (including the resolved `uri` string).
			Store::Foundation::Vocabulary::IPC::Env::As_External_URI::Const | Store::Foundation::Vocabulary::IPC::Env::Resolve_External_URI::Const => {
				let URIStr = ArgString(&Arguments, 0);

				// Parse the URI into its components so VS Code can
				// reconstruct the URI object without
				// undefined fields. A malformed URI falls back to the
				// empty file URI; only a literal that cannot parse at all
				// is refused.
				match URIStr
					.parse::<url::Url>()
					.or_else(|_| url::Url::parse("file:///"))

				{
					Ok(Parsed) => {
						match crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::ResolveWithTunnel::Fn(
							&Parsed,

							&RunTime.Environment,
						)
						.await
						{
							Ok(Resolved) => Ok(
								crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::Components::Fn(
									&Resolved,
								),
							),

							Err(Why) => Err(format!(
								"asExternalUri: {} ({})",

								URIStr, Why
							)),
						}
					},

					Err(Why) => {
						Err(format!("invalid URI: {} ({})", URIStr, Why))
					},
				}
			},

			// Native host commands
			Store::Foundation::Vocabulary::IPC::Native::Show_Item_In_Folder::Const => {
				ShowItemInFolder(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::Native::Open_External::Const => {
				OpenExternal(RunTime.clone(), Arguments).await
			},

			// Diagnostic: webview -> Mountain dev-log bridge.
			// First arg is a tag ("boot", "extService", ...), second is the
			// message, rest are optional structured fields we stringify.
			// Added so workbench.js can surface diagnostic state into the
			// same Mountain.dev.log that carries Rust-side events.
			Store::Foundation::Vocabulary::IPC::Diagnostic::Log::Const => {
				let Tag = ArgStringOr(&Arguments, 0, "webview");

				let Message = ArgString(&Arguments, 1);

				let Extras = match Arguments.len() > 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(2)
							.map(|V| {
								let S = M!(serde_json::to_string(V) |> Default);

								// Char-aware truncation - JSON-encoded
								// values may
								// embed multi-byte UTF-8 (extension names,
								// repo
								// paths with non-ASCII, debug payloads).
								// Slicing
								// at a fixed byte offset can land
								// mid-codepoint
								// and panic the tokio worker.
								match S.len() > 240 {
									true => {
										let CutAt = S
											.char_indices()
											.map(|(Index, _)| Index)
											.take_while(|Index| *Index <= 240)
											.last()
											.unwrap_or(0);

										format!("{}...", &S[..CutAt])
									},
									false => S,
								}
							})
							.collect();

						format!(" {}", Tail.join(" "))
					},

					false => String::new(),
				};

				let mut Recorded = false;

				// Structured envelope: another Element's diagnostic sink sent a
				// `Render_JSON` record as the message. Reuse its stable code,
				// fields and correlation IDs when the code is in the shared
				// registry; unknown envelopes fall through to the legacy path.
				if let Ok(Envelope) =
					serde_json::from_str::<serde_json::Value>(&Message)

				{
					if let Some(Code) = Envelope
						.get("code")
						.and_then(|Value| Value.as_str())
						.and_then(Hosted::Diagnostic::Code::From_Str)

					{
						let Text = Envelope
							.get("message")
							.and_then(|Value| Value.as_str())
							.unwrap_or_default();

						let OwnedFields:Vec<(String, String)> = Envelope
							.get("fields")
							.and_then(|Value| Value.as_object())
							.map(|Map| {
								Map.iter()
									.map(|(Key, Value)| {
										(
											Key.clone(),

											Value
												.as_str()
												.map(str::to_string)
												.unwrap_or_else(|| {
													Value.to_string()
												}),
										)
									})
									.collect()
							})
							.unwrap_or_default();

						let Fields:Vec<(&str, &str)> = OwnedFields
							.iter()
							.map(|(Key, Value)| {
								(Key.as_str(), Value.as_str())
							})
							.collect();

						let Correlation = Hosted::Diagnostic::Correlation {
							SessionID: Envelope
								.get("sessionID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),

							RunID: Envelope
								.get("runID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),

							RequestID: Envelope
								.get("requestID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),
						};

						// swallow-policy: justified: Diagnostic Log Event_With_Correlation returns the record; not a failure
						let _ = Hosted::Diagnostic::Log::Event_With_Correlation(
							Correlation,

							Code,

							Text,

							&Fields,
						);

						Recorded = true;
					}
				}

				if !Recorded {
					if Message.starts_with("error: ") {
						Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogError,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					} else if Message.starts_with("warn: ") {
						Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogWarning,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					} else {
						Hosted::Diagnostic_Verbose!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogMessage,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					}
				}

				dev_log!("diagnostic", "[{}] {}{}", Tag, Message, Extras);

				Discard::Ack::Fn(Reason::New("Diagnostic:Logged"))
			},

			// `diagnostic:getBootMarks` - webview performance-mark round-trip:
			// emit a request id, wait (1500 ms) for the Sky listener to answer
			// through `diagnostic:bootMarksResponse`.
			Store::Foundation::Vocabulary::IPC::Diagnostic::Get_Boot_Marks::Const => {
				Diagnostic::BootMarks::Dispatch::Get::Fn(ApplicationHandle.clone()).await
			},

			// The webview's answer to the boot-marks request.
			"diagnostic:bootMarksResponse" => {
				Diagnostic::BootMarks::Dispatch::Respond::Fn(Arguments).await
			},

			// Command registry commands. Stock VS Code
			// `MainThreadCommands` / `CommandService` channel methods
			// are `executeCommand` and `getCommands`; Mountain's
			// Effect-TS rail uses `execute` / `getAll`. Alias both.
			Store::Foundation::Vocabulary::IPC::Commands::Execute::Const | Store::Foundation::Vocabulary::IPC::Commands::Execute_Command::Const => {
				CommandsExecute(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::Commands::Get_All::Const | Store::Foundation::Vocabulary::IPC::Commands::Get_Commands::Const => {
				call!(rt, "commands", CommandsGetAll)
			},

			// The command-registry lifecycle wires are typed Disabled rows
			// (`RendererOwnedCommandRegistry`): the commands live on the
			// renderer/Cocoon side and the typed Disabled check acknowledges them.
			// Extension host commands - routed through ExtensionsRouter
			command if command.starts_with("extensions:") => {
				Extensions::ExtensionsRouter::Routing::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Singular `extension:*` compatibility aliases (the handler
			// registry's path-derived spelling). Rewrite onto the plural
			// family so install/uninstall/getManifest share one implementation.
			command if command.starts_with("extension:") => {
				let Rewritten = match command {
					"extension:zIP" => String::from("extensions:zip"),

					_ => command.replacen("extension:", "extensions:", 1),
				};

				Extensions::ExtensionsRouter::Routing::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&Rewritten,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Grove service registry commands (Spine JSON): registerService,
			// updateService, heartbeat, unregisterService, getServiceInfo,
			// getAllServices. `Grove::Contract::Route` answers ServiceRegistrationResult
			// or ServiceRegistration JSON; unknown `grove:*` commands refuse.
			command if command.starts_with("grove:") => {
	Grove::Contract::Route::Fn(&command, &Arguments)
					.unwrap_or_else(|| Err(format!("Unhandled grove command: {}", command)))
			},

			// Main-process `webview` channel (R5): find-in-frame requests are
			// forwarded to the renderer as Tauri events; the renderer bridge
			// performs the find and publishes `onFoundInFrame`.
			command if command.starts_with("webview:") => {
				Webview::Route::Fn(&ApplicationHandle, &command, &Arguments)
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: webview.{}",

							command.trim_start_matches("webview:")
						))
					})
			},

			// Profile-storage change listener: event-only channel
			// (`onDidChange` is delivered through ChannelServer listeners);
			// direct calls have no handler.
			command if command.starts_with("profileStorageListener:") => {
				Err(format!(
					"Method not found: profileStorageListener.{} (event-only \
					 channel)",
					command.trim_start_matches("profileStorageListener:")
				))
			},

			// Former stub channels now served from Mountain: keyboardLayout,
			// externalTerminal, sign, userDataProfiles, watcher, urlHandler and
			// the MCP channels.
			command if command.starts_with("keyboardLayout:") => {
				KeyboardLayout::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: keyboardLayout.{}",

						command.trim_start_matches("keyboardLayout:")
					))
				})
			},

			command if command.starts_with("externalTerminal:") => {
				ExternalTerminal::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: externalTerminal.{}",

						command.trim_start_matches("externalTerminal:")
					))
				})
			},

			command if command.starts_with("sign:") => {
				Sign::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sign.{}",

						command.trim_start_matches("sign:")
					))
				})
			},

			command if command.starts_with("userDataProfiles:") => {
				UserDataProfiles::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataProfiles.{}",

						command.trim_start_matches("userDataProfiles:")
					))
				})
			},

			command if command.starts_with("watcher:") => {
				Watcher::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: watcher.{}",

						command.trim_start_matches("watcher:")
					))
				})
			},

			command if command.starts_with("urlHandler:") => {
				URLHandler::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: urlHandler.{}",

						command.trim_start_matches("urlHandler:")
					))
				})
			},

			// URL service channel (`url`): `open` opens through registered
			// extension openers or the platform opener; `create` builds the
			// URI; `registerHandler` acks. `url:registerExternalUriOpener`
			// stays owned by its constant arm below.
			command
				if command.starts_with("url:")

					&& command != Store::Foundation::Vocabulary::IPC::URL::Register_External_URI_Opener::Const =>
			{
				URLService::Route::Fn(RunTime.clone(), &command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: url.{}",

							command.trim_start_matches("url:")
						))
					})
			},

			command
				if command.starts_with("mcpManagement:")

					|| command.starts_with("mcpWorkbenchManagement:")

					|| command.starts_with("mcpGalleryManifest:")

					|| command.starts_with("NativeMcpDiscoveryHelper:") =>
			{
				MCP::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			command if command.starts_with("mcpGateway:") => {
				Err(format!(
					"Method not found: mcpGateway.{}",

					command.trim_start_matches("mcpGateway:")
				))
			},

			// Checksum channel: SHA-256 hex of the string argument.
			command if command.starts_with("checksum:") => {
				Checksum::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: checksum.{}",

						command.trim_start_matches("checksum:")
					))
				})
			},

			// Telemetry appender channels: local log plus consent-gated delivery
			// through the shared telemetry owner.
			command
				if command.starts_with("telemetryAppender:")

					|| command.starts_with("customEndpointTelemetry:") =>
			{
				Telemetry::Route(&command, &Arguments, &RunTime.Environment).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// GitHub service channels: leases, credentials from the existing
			// authentication owner and API requests over the shared outbound
			// client.
			Store::Foundation::Vocabulary::IPC::GitHub::Acquire_Anonymous_Client::Const => {
				GitHubAcquireAnonymousClient::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Acquire_Client::Const => {
				GitHubAcquireClient::Fn(&Arguments, &RunTime.Environment).await
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Release_Client::Const => {
				GitHubReleaseClient::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Request::Const => {
				GitHubRequest::Fn(&Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Cancel_Request::Const => {
				GitHubCancelRequest::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Credentials_Resolve_Client::Const => {
				GitHubCredentialsResolveClient::Fn(&Arguments, &RunTime.Environment).await
			},

			Store::Foundation::Vocabulary::IPC::GitHub::Credentials_Get_Token::Const => {
				GitHubCredentialsGetToken::Fn(&Arguments, &RunTime.Environment).await
			},

			// Local transcription channel: the on-device speech engine contract
			// answers the honest unavailable state while no engine exists.
			Store::Foundation::Vocabulary::IPC::Local_Transcription::Get_Model_Status::Const => {
				LocalTranscriptionGetModelStatus::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Local_Transcription::Import_Model::Const => {
				LocalTranscriptionImportModel::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Local_Transcription::Start::Const => {
				LocalTranscriptionStart::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Local_Transcription::Push_Audio::Const => {
				LocalTranscriptionPushAudio::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Local_Transcription::Stop::Const => {
				LocalTranscriptionStop::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Local_Transcription::Cancel::Const => {
				LocalTranscriptionCancel::Fn(&Arguments)
			},

			// Out-of-box model endpoint channel: the typed `Chat/ModelEndpoint`
			// contract over the configured OpenAI-compatible endpoint; an
			// unconfigured endpoint answers the honest unavailable state.
			Store::Foundation::Vocabulary::IPC::Language_Model_Endpoint::Describe::Const => {
				LanguageModelEndpointDescribe::Fn(&Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Language_Model_Endpoint::Complete::Const => {
				LanguageModelEndpointComplete::Fn(&Arguments).await
			},

			// Policy channel: empty policy registry.
			command if command.starts_with("policy:") => {
				Policy::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: policy.{}",

						command.trim_start_matches("policy:")
					))
				})
			},

			// Utility process worker channel: accepted with no worker process.
			command if command.starts_with("utilityProcessWorker:") => {
				UtilityProcessWorker::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: utilityProcessWorker.{}",

						command.trim_start_matches("utilityProcessWorker:")
					))
				})
			},

			// Playwright automation channel: no automation engine attached.
			command if command.starts_with("playwright:") => {
				Playwright::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: playwright.{}",

						command.trim_start_matches("playwright:")
					))
				})
			},

			// User data sync family: Settings Sync is explicitly disabled in
			// Land (product.json configurationSync.store is null); bootstrap
			// reads report the upstream no-store state (uninitialized status,
			// no account/store/machines), state changes are refused and the
			// sync util channel is refused.
			command
				if command.starts_with("userDataSync:")

					|| command.starts_with("userDataSyncAccount:")

					|| command.starts_with("userDataSyncStoreManagement:")

					|| command.starts_with("userDataAutoSync:")

					|| command.starts_with("userDataSyncMachines:")

					|| command.starts_with("IUserDataSyncResourceProviderService:") =>
			{
				UserDataSync::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// User data sync util channel: refused while Settings Sync is
			// disabled (no renderer-backed sync util service exists).
			command if command.starts_with("userDataSyncUtil:") => {
				UserDataSyncUtil::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataSyncUtil.{}",

						command.trim_start_matches("userDataSyncUtil:")
					))
				})
			},

			// Shared web content extractor channel: no extractor available.
			command if command.starts_with("sharedWebContentExtractor:") => {
				SharedWebContentExtractor::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sharedWebContentExtractor.{}",

						command.trim_start_matches("sharedWebContentExtractor:")
					))
				})
			},

			// Language pack channel: no packs configured/installed.
			command if command.starts_with("languagePacks:") => {
				LanguagePacks::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languagePacks.{}",

						command.trim_start_matches("languagePacks:")
					))
				})
			},

			// Extension tips channel: no tips provider configured.
			command if command.starts_with("extensionTipsService:") => {
				ExtensionTipsService::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionTipsService.{}",

						command.trim_start_matches("extensionTipsService:")
					))
				})
			},

			// Language detection channel: no detection model configured.
			command if command.starts_with("languageDetection:") => {
				LanguageDetection::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languageDetection.{}",

						command.trim_start_matches("languageDetection:")
					))
				})
			},

			// Diagnostics channel: real system/performance info via sysinfo.
			command if command.starts_with("diagnostics:") => {
				Diagnostics::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: diagnostics.{}",

						command.trim_start_matches("diagnostics:")
					))
				})
			},

			// Browser view group channel: single Tauri webview, no Electron views.
			command if command.starts_with("browserViewGroup:") => {
				BrowserViewGroup::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: browserViewGroup.{}",

						command.trim_start_matches("browserViewGroup:")
					))
				})
			},

			// Extension gallery manifest channel: process-local setter.
			command if command.starts_with("extensionGalleryManifest:") => {
				ExtensionGalleryManifest::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionGalleryManifest.{}",

						command.trim_start_matches("extensionGalleryManifest:")
					))
				})
			},

			// Extension gallery channel family (`extensionGallery:*` /
			// `extensionsGallery:*`): manifest and gallery service requests
			// delegate to `ExtensionManagement::Gallery`.
			command
				if command.starts_with("extensionGallery:")

					|| command.starts_with("extensionsGallery:") =>
			{
				Extensions::GalleryManifest::Contract::Route::Fn(&command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: {}",

							command.replacen(':', ".", 1)
						))
					})
			},

			// Product channel family: product configuration and host version.
			command if command.starts_with("product:") => {
				Product::ProductRouter::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: product.{}",

						command.trim_start_matches("product:")
					))
				})
			},

			// V8 inspector profiling channel: process-local start/stop timestamps.
			command if command.starts_with("v8InspectProfiling:") => {
				V8InspectProfiling::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: v8InspectProfiling.{}",

						command.trim_start_matches("v8InspectProfiling:")
					))
				})
			},

			// Test results channel: process-local results list.
			command if command.starts_with("test:") => {
				TestResults::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: test.{}",

						command.trim_start_matches("test:")
					))
				})
			},

			// Download channel - routed through Download
			command if command.starts_with("download:") => {
				Download::route::Fn(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Terminal commands - routed through TerminalRouter
			command
				if command.starts_with("terminal:")

					|| command.starts_with("localPty:") =>
			{
				Terminal::TerminalRouter::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Output channel commands - routed through OutputRouter
			command if command.starts_with("output:") => {
				Output::OutputRouter::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Text model + textFile commands - routed through ModelRouter
			command
				if command.starts_with("textFile:")

					|| command.starts_with("model:")

					|| command.starts_with("text:")

					|| command == Store::Foundation::Vocabulary::IPC::Workspace::Open_Text_Document::Const =>
			{
				Model::ModelRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Storage commands (additional)
			Store::Foundation::Vocabulary::IPC::Storage::Delete::Const => {
				call!(rt, "storage", Store::Foundation::Vocabulary::IPC::Storage::Delete::Const, StorageDelete, Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Keys::Const => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage::Keys::Const);

				StorageKeys(RunTime.clone()).await
			},

			// Progress commands
			Store::Foundation::Vocabulary::IPC::Progress::Begin::Const => {
				call!(
					app,

					"progress",

					Store::Foundation::Vocabulary::IPC::Progress::Begin::Const,

					ProgressBegin,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Progress::Report::Const => {
				call!(
					app,

					"progress",

					Store::Foundation::Vocabulary::IPC::Progress::Report::Const,

					ProgressReport,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Progress::End::Const => {
				call!(app, "progress", Store::Foundation::Vocabulary::IPC::Progress::End::Const, ProgressEnd, Arguments)
			},

			// QuickInput commands
			Store::Foundation::Vocabulary::IPC::Quick_Input::Show_Quick_Pick::Const => {
				call!(
					rt,

					"quickinput",

					Store::Foundation::Vocabulary::IPC::Quick_Input::Show_Quick_Pick::Const,

					QuickInputShowQuickPick,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Quick_Input::Show_Input_Box::Const => {
				call!(
					rt,

					"quickinput",

					Store::Foundation::Vocabulary::IPC::Quick_Input::Show_Input_Box::Const,

					QuickInputShowInputBox,

					Arguments
				)
			},

			// Workspaces commands - routed through WorkSpacesRouter
			command if command.starts_with("workspaces:") => {
				Workspaces::WorkSpacesRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Extension host commands - routed through ExtensionHostRouter
			command
				if command.starts_with("extensionHostStarter:")

					|| command.starts_with("extensionhostdebugservice:")

					|| command == Store::Foundation::Vocabulary::IPC::Cocoon::Extension_Host_Message::Const =>
			{
				ExtensionHost::ExtensionHostRouter::route::Fn(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Themes commands - routed through ThemesRouter
			command if command.starts_with("themes:") => {
				ThemesRoute(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Search commands. Stock VS Code `SearchService` channel
			// uses `textSearch` / `fileSearch`; Mountain's Effect-TS
			// rail uses `findInFiles` / `findFiles`. Alias both.
			command if command.starts_with("search:") => {
				Search::SearchRouter::route(
					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// `workspace:find` (Wind swallow rule) and `workspace:findFiles`
			// (Grove's vscode.workspace.findFiles bridge) share the search
			// file-finder. Accept the positional include/exclude shape and the
			// `{ include, exclude }` object shape.
			"workspace:find" | "workspace:findFiles" => {
				let Object = Arguments
					.first()
					.and_then(Value::as_object)
					.map(|Object| {
						(
							Object.get("include").cloned(),

							Object.get("exclude").cloned(),
						)
					});

				let Effective = match Object {
					Some((Include, Exclude)) => vec![
						Include
							.filter(|Value| !Value.is_null())
							.unwrap_or_else(|| json!("**/*")),
						Exclude.unwrap_or(Value::Null),
					],

					None => {
						if Arguments.is_empty() {
							vec![json!("**/*")]
						} else {
							Arguments
						}
					},
				};

				SearchFindFiles(RunTime.clone(), Effective).await
			},

			// Decorations commands
			Store::Foundation::Vocabulary::IPC::Decorations::Get::Const => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations::Get::Const,

					DecorationsGet,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations::Get_Many::Const => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations::Get_Many::Const,

					DecorationsGetMany,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations::Set::Const => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations::Set::Const,

					DecorationsSet,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations::Clear::Const => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations::Clear::Const,

					DecorationsClear,

					Arguments
				)
			},

			// WorkingCopy commands
			Store::Foundation::Vocabulary::IPC::Working_Copy::Is_Dirty::Const => {
				call!(
					rt,

					"workingcopy",

					Store::Foundation::Vocabulary::IPC::Working_Copy::Is_Dirty::Const,

					WorkingCopyIsDirty,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy::Set_Dirty::Const => {
				call!(
					rt,

					"workingcopy",

					Store::Foundation::Vocabulary::IPC::Working_Copy::Set_Dirty::Const,

					WorkingCopySetDirty,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy::Get_All_Dirty::Const => {
				dev_log!("workingcopy", "{}", Store::Foundation::Vocabulary::IPC::Working_Copy::Get_All_Dirty::Const);

				WorkingCopyGetAllDirty(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy::Get_Dirty_Count::Const => {
				dev_log!("workingcopy", "{}", Store::Foundation::Vocabulary::IPC::Working_Copy::Get_Dirty_Count::Const);

				WorkingCopyGetDirtyCount(RunTime.clone()).await
			},

			// Keybinding commands - routed through KeybindingRouter
			command if command.starts_with("keybinding:") => {
				KeybindingRoute(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Label commands - routed through LabelRouter
			command if command.starts_with("label:") => {
				Label::route(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Navigation history commands - routed through HistoryRouter
			command if command.starts_with("history:") => {
				History::route(
					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Notification commands - routed through NotificationRouter
			command if command.starts_with("notification:") => {
				Notification::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Lifecycle commands - routed through LifecycleRouter
			command if command.starts_with("lifecycle:") => {
				Lifecycle::Router::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Git commands - routed through GitRouter
			command if command.starts_with("git:") => {
				Git::Router::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// NativeHost commands - routed through NativeHostRouter
			command if command.starts_with("nativeHost:") => {
				NativeHost::Router::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// `nativeDialog:*` - the standalone dialog atoms (the same
			// implementations NativeHost delegates to).
			command if command.starts_with("nativeDialog:") => {
				match command {
					"nativeDialog:showOpenDialog" => {
						NativeDialog::ShowOpenDialog::Fn(
							ApplicationHandle.clone(),

							Arguments,
						)
						.await
					},

					"nativeDialog:parseDialogFilters" => {
						let Options = Arguments
							.first()
							.cloned()
							.unwrap_or(Value::Null);

						let Filters =
							NativeDialog::ParseDialogFilters::Fn(&Options);

						Ok(json!(Filters
							.into_iter()
							.map(|Filter| json!({
								"extensions": Filter.Extensions,
								"name": Filter.Name,
							}))
							.collect::<Vec<_>>()))
					},

					_ => Err(format!(
						"Method not found: nativeDialog.{}",

						command.trim_start_matches("nativeDialog:")
					)),
				}
			},

			// Extension lock commands - one exclusive lock per extension id
			// across every window (`IExtensionLockService`).
			command if command.starts_with("extensionLock:") => {
				ExtensionLock::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Managed settings channels - the desktop workbench reads the
			// well-known managed-settings.json file and the OS-native policy
			// store through these.
			command
				if command.starts_with("nativeManagedSettings:")

					|| command.starts_with("fileManagedSettings:")

					|| command.starts_with("managedSettings:") =>
			{
				ManagedSettings::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Configuration commands - routed through ConfigurationRouter
			// Also handles environment:get and workbench:getConfiguration
			command
				if command.starts_with("configuration:")

					|| command == Store::Foundation::Vocabulary::IPC::Environment::Get::Const
					|| command == Store::Foundation::Vocabulary::IPC::Workbench::Get_Configuration::Const =>
			{
				Configuration::Router::route::Fn(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// IPC status commands
			"mountain_get_status" => {
				let status = json!({
					"connected": true,
					"version": "1.0.0"
				});

				Ok(status)
			},

			"mountain_get_configuration" => {
				// Return the live effective configuration object: the merged
				// base, every open folder's workspaceFolder layer in index
				// order, and the in-memory `Memory` layer (shared read helper).
				let Config = crate::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead::Fn(
					RunTime.Environment.as_ref(),

					None,
				)
				.await
				.unwrap_or_else(|_| {
					RunTime
						.Environment
						.ApplicationState
						.Configuration
						.GetGlobalConfiguration()
				});

				Ok(Config)
			},

			"mountain_get_services_status" => {
				let CocoonConnected =
					Vine::Client::Connection::IsClientConnected::Fn("cocoon-main");

				Ok(json!({
					"cocoon": { "connected": CocoonConnected },
					"vine": { "running": true }
				}))
			},

			"mountain_get_state" => {
				let FolderCount = RunTime
					.Environment
					.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.len();

				Ok(json!({
					"workspace": { "folderCount": FolderCount },
					"activeDocument": RunTime.Environment.ApplicationState.Workspace.GetActiveDocumentURI()
				}))
			},

			// =====================================================================
			// File system command ALIASES
			// VS Code's DiskFileSystemProviderClient calls
			// readFile/writeFile/rename but Mountain's original handlers use
			// read/write/move.
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::File::Realpath::Const => FileRealpath(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File::Open::Const => {
				// Buffered saves (file:open -> file:write numeric fd ->
				// file:close) bypass the whole-file write hooks below. Capture
				// the previous user settings text before the descriptor is
				// created (create:true truncates) and remember it for
				// file:close, where NotifySavedConfiguration diffs the file now
				// on disk and notifies Sky/Cocoon once.
				let Target = Arguments.first().cloned().unwrap_or(Value::Null);

				let Previous =
					CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileOpenFd(Arguments).await;

				if let (Some(PreviousText), Ok(FdValue)) = (Previous, &Outcome) {
					if let Some(Fd) = FdValue.as_u64() {
						RecordPendingFdConfigurationSave(
							Fd,

							PreviousText,

							Target,
						);
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File::Close::Const => {
				let Fd =
					Arguments.first().and_then(Value::as_u64).unwrap_or(0);

				let Outcome = FileCloseFd(Arguments).await;

				if let Some((PreviousText, Target)) =
					TakePendingFdConfigurationSave(Fd)

				{
					NotifySavedConfiguration(
						&RunTime.Environment,

						&PreviousText,

						&Target,
					)
					.await;
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File::Clone_File::Const => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			// =====================================================================

			// Wind's `Files/Live.ts` calls `UserInterface.ShowOpenDialog` via
			// IPC and expects a bare `string[]` (file paths). The
			// `NativeShowOpenDialog` handler returns `{ canceled, filePaths }`.
			// Unwrap here so Wind's `Array.isArray(Result) ? Result : []`
			// finds the array rather than silently falling back to `[]`.
			// Wind's dialog redirects (`dialog:showOpenDialog`/`showOpenDialog`)
			// land on the same handler.
			"UserInterface.ShowOpenDialog"
			| "dialog:showOpenDialog"
			| "showOpenDialog" => {
				match NativeShowOpenDialog(ApplicationHandle.clone(), Arguments)
					.await
				{
					Ok(Response) => {
						let Paths = M!(Response
							|> Key("filePaths")
							|> Listed
							|> Map(|V| V.clone())
							|> Default);

						Ok(Value::Array(Paths))
					},

					Err(Error) => Err(Error),
				}
			},

			// Wind's `Files/Live.ts` calls `UserInterface.ShowSaveDialog` via
			// IPC and expects a bare path string (or undefined).
			// Wind's dialog redirects (`dialog:showSaveDialog`/`showSaveDialog`)
			// land on the same handler.
			"UserInterface.ShowSaveDialog"
			| "dialog:showSaveDialog"
			| "showSaveDialog" => {
				UserInterfaceShowSaveDialog(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await
			},

			// VS Code's `IWindowsMainService.getWindowCount()` equivalent
			// for the renderer side. Land runs a single window; returning
			// 1 is accurate and avoids the "last window" guard in VS Code's
			// lifecycle service from suppressing quit prompts.
			Store::Foundation::Vocabulary::IPC::Window::Get_Active_Window_Count::Const => Ok(json!(1)),

			// `window:setTitle` - explicit title override from extensions
			// or the workbench title service.
			Store::Foundation::Vocabulary::IPC::Window::Set_Title::Const => {
				dev_log!("window", "{}", command);

				let Title = ArgString(&Arguments, 0);

				match Title.is_empty() {
					false => {
						match ApplicationHandle.get_webview_window("main") {
							Some(Win) => {
								// swallow-policy: justified: window may already be closed; title update failure is an expected failure
								let _ = Win.set_title(&Title);
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Window:TitleSet"))
			},

			// `window:setZoom` / `window:getZoom` - real native webview zoom
			// backed by Tauri's `WebviewWindow::set_zoom` and the workspace
			// `WindowStateDTO.ZoomLevel`. Literal wire names: the Common
			// Channel registry does not carry them yet; Wind's `webFrame`
			// calls these exact names and keeps the `--zoom-level` CSS
			// property as a browser fallback.
			"window:setZoom" => {
				dev_log!("window", "window:setZoom");

				#[cfg(not(feature = "ReactorWorkspaceState"))]
				{
				NativeHost::Window::Chrome::WindowExtras::Set_Zoom::Fn(
					&ApplicationHandle,

					&RunTime,

					&Arguments,
				)
				}

				#[cfg(feature = "ReactorWorkspaceState")]
				{
					NativeHost::Window::Chrome::WindowExtras::Set_Zoom::Fn(
						&ApplicationHandle,

						&RunTime,

						&Arguments,
					)
					.await
				}
			},

			"window:getZoom" => {
				NativeHost::Window::Chrome::WindowExtras::Get_Zoom::Fn(&ApplicationHandle, &RunTime)
			},

			// Electron BrowserView management - not applicable under Tauri.
			// updateKeybindings/updateTheme/updateConfiguration forward the
			// payload to Sky so webview overlays receive live config updates.
			// openDevTools/closeDevTools are typed Disabled rows
			// (`NoEmbeddedBrowserView`).
			Store::Foundation::Vocabulary::IPC::Browser_View::Update_Keybindings::Const => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/keybindings-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:KeybindingsForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View::Update_Theme::Const => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/theme-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:ThemeForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View::Update_Configuration::Const => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/configuration-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:ConfigurationForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View::Get_Browser_Views::Const => Ok(serde_json::json!([])),

			// =====================================================================
			// Update service - release feed check; install stays the platform's job
			// =====================================================================
			"update:_getInitialState" => UpdateGetInitialState().await,

			Store::Foundation::Vocabulary::IPC::Update::Is_Latest_Version::Const => {
				UpdateIsLatestVersion(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Update::Check_For_Updates::Const => {
				UpdateCheckForUpdates(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Update::Download_Update::Const => {
				UpdateDownloadUpdate(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Update::Apply_Update::Const => {
				UpdateApplyUpdate(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Update::Quit_And_Install::Const => {
				UpdateQuitAndInstall(ApplicationHandle.clone(), RunTime.clone()).await
			},

			"update:_applySpecificUpdate" => {
				UpdateApplySpecificUpdate(Arguments).await
			},

			// Internal-org and early-staging feed selection have no Land
			// backing feed (the public GitHub release feed is the only one);
			// both wires are typed Disabled rows (`NoUpdateBackingFeed`).
			// =====================================================================
			// Menubar
			// =====================================================================
			// VS Code fires `updateMenubar` on every active-editor / dirty /
			// selection change. The high-frequency fast-path above updates the
			// native application menu owner for every call; this wire has no
			// separate Echo arm because `Menubar_Update_Menubar` stays in the
			// high-frequency classification.

			// =====================================================================
			// URL handler
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::URL::Register_External_URI_Opener::Const => {
				// Two accepted shapes:
				//   positional: [0] opener_id: String, [1] schemes: String |
				//     String[], [2] extension_id: String, [3] options?: Object
				//   object: { id | openerId, schemes, extensionId, options?,
				//     label?, priority? }
				let (
					OpenerID,

					SchemesValue,

					ExtensionIDValue,

					OptionsValue,

					LabelValue,
				) = match Arguments.first() {
					Some(Value::Object(Object)) => (
						Object
							.get("id")
							.or_else(|| Object.get("openerId"))
							.or_else(|| Object.get("openerID"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Object
							.get("schemes")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("extensionId")
							.or_else(|| Object.get("extension"))
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("options")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("label")
							.cloned()
							.unwrap_or(Value::Null),
					),

					_ => (
						Arguments
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Arguments
							.get(1)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(2)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(3)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(4)
							.cloned()
							.unwrap_or(Value::Null),
					),
				};

				let ExtensionID = match &ExtensionIDValue {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("value")
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),

					_ => String::new(),
				};

				let mut Schemes:Vec<String> = Vec::new();

				match &SchemesValue {
					Value::Array(Items) => {
						for Item in Items {
							if let Some(Text) = Item.as_str() {
								let Scheme = Text.trim().to_lowercase();

								if !Scheme.is_empty()

									&& !Schemes.contains(&Scheme)

								{
									Schemes.push(Scheme);
								}
							}
						}
					},

					Value::String(Text) => {
						let Scheme = Text.trim().to_lowercase();

						if !Scheme.is_empty() {
							Schemes.push(Scheme);
						}
					},

					_ => {},
				}

				let Label = match &LabelValue {
					Value::String(Text) => Text.clone(),

					_ => OptionsValue
						.get("label")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),
				};

				let Priority = OptionsValue
					.get("priority")
					.and_then(Value::as_i64)
					.or_else(|| {
						OptionsValue
							.get("priority")
							.and_then(Value::as_f64)
							.map(|Number| Number as i64)
					});

				let RegisteredAt = Hosted::Time::Now_Millis::Fn();

				dev_log!(
					"url",

					"url:registerExternalUriOpener: id={} ext={} schemes={:?}",

					OpenerID,

					ExtensionID,

					Schemes
				);

				if !OpenerID.is_empty() {
					let State = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services;crate::MainThreadWrite!(

					State.URIOpeners, Insert(
						OpenerID.clone(),

						json!({
							"extensionId": ExtensionID.clone(),
							"id": OpenerID.clone(),
							"kind": "externalUriOpener",
							"label": Label.clone(),
							"options": OptionsValue.clone(),
							"priority": Priority,
							"registeredAt": RegisteredAt,
							"schemes": Schemes.clone(),
							"source": "url:registerExternalUriOpener",
							"state": "Registered",
						}),
					));

					use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;

					for Scheme in &Schemes {
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.InsertExternalURIOpener(
								Scheme.to_string(),

								ExternalURIOpenerRegistration {
									Scheme:Scheme.to_string(),
									ExtensionID:ExtensionID.clone(),
									OpenerID:OpenerID.clone(),
								},
							)
							.await;
					}
				}

				Discard::Ack::Fn(Reason::New("URL:OpenerRegistered"))
			},

			// =====================================================================
			// Encryption
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::Encryption::Encrypt::Const => Encrypt(Arguments).await,

			Store::Foundation::Vocabulary::IPC::Encryption::Decrypt::Const => Decrypt(Arguments).await,

			// =====================================================================
			// Process introspection - Wind queries platform/arch/pid/memory
			// =====================================================================
			// VS Code's shared-process service calls these for diagnostics and
			// for the "About" dialog. Most values are also in
			// ISandboxConfiguration but Wind may request them independently
			// after boot.
			Store::Foundation::Vocabulary::IPC::Process::Get_Platform::Const => {
				Ok(json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}))
			},

			Store::Foundation::Vocabulary::IPC::Process::Get_Arch::Const => {
				Ok(json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}))
			},

			Store::Foundation::Vocabulary::IPC::Process::Get_PID::Const => Ok(json!(std::process::id())),

			Store::Foundation::Vocabulary::IPC::Process::Get_Exec_Path::Const => {
				Ok(json!(
					M!(std::env::current_exe() |> Default)
						.to_string_lossy()
						.into_owned()
				))
			},

			Store::Foundation::Vocabulary::IPC::Process::Get_Memory_Info::Const => {
				// Electron's `process.getProcessMemoryInfo()` shape, in
				// KILOBYTES (VS Code's About/diagnostics panel multiplies
				// accordingly). Real resident-set numbers via sysinfo;
				// peak and private/shared splits aren't exposed by
				// sysinfo, so resident is reported for all three
				// resident-derived fields - close enough for the
				// diagnostics display this feeds.
				let ResidentKB = sysinfo::get_current_pid()
					.ok()
					.and_then(|PID| {
						let mut System = sysinfo::System::new().ok()?;

						System.refresh_processes(
							sysinfo::ProcessesToUpdate::Some(&[PID]),

							true,
						);

						System
							.process(PID)
							.map(|Process| Process.memory() / 1024)
					})
					.unwrap_or(0);

				Ok(json!({
					"workingSetSize": ResidentKB,
					"peakWorkingSetSize": ResidentKB,
					"privateBytes": ResidentKB,
					"sharedBytes": 0u64,
				}))
			},

			Store::Foundation::Vocabulary::IPC::Process::Get_CPU_Info::Const => {
				// Return a single-entry array matching Node.js `os.cpus()`
				// shape.
				Ok(json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "user": 0u64, "nice": 0u64, "sys": 0u64, "idle": 0u64, "irq": 0u64 },
				}]))
			},

			// Tree-view child lookup from the renderer side. Sends the
			// vanilla `ExtHostTreeViews.$getChildren` request to Cocoon;
			// the legacy typed gRPC `GetTreeChildren` handler was removed
			// (no RPC in `Vine.proto` reaches it). Invoked by the Wind/Sky
			// tree-view bridge so the UI can request children directly
			// without waiting for Cocoon to ask first. Delegated to atomic
			// handler.
			Store::Foundation::Vocabulary::IPC::Tree::Get_Children::Const => {
				TreeGetChildren(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// Workbench checkbox toggles (`onDidChangeCheckboxState`): mirror
			// `{ viewId, updates: [{ treeItemHandle, newState }] }` into
			// `ActiveTreeViews[viewId].CheckboxStates` and forward
			// `$treeView:checkboxChanged` to Cocoon (which calls
			// `ExtHostTreeViews.$changeCheckboxState`).
			"tree:checkboxChanged" | "tree.checkboxChanged" => {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Change::CheckboxChanged::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `tree:hasResolve` asks the ext host whether the tree data provider
			// implements `resolveTreeItem` (`ExtHostTreeViews.$hasResolve`) and
			// mirrors the boolean into `ActiveTreeViews[viewId].HasResolve`.
			"tree:hasResolve" | "tree.hasResolve" => {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Resolve::HasResolve::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `treeView.reveal(element)` - focus/expand a specific item in the
			// tree. Emits a Sky event that triggers
			// `IViewsService.openView(viewID)`.
			"tree.reveal" | Store::Foundation::Vocabulary::IPC::Tree::Reveal::Const => {
				use tauri::Emitter;

				let ViewID = ArgString(&Arguments, 0);

				let Handle = ArgString(&Arguments, 1);

				let Options = ArgVal(&Arguments, 2);

				dev_log!(
					"ipc",

					"tree.reveal viewId={} handle={}",

					ViewID,

					Handle
				);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle.emit(
					"sky://tree-view/reveal",

					json!({
						"viewId": ViewID,
						"handle": Handle,
						"options": Options,
					}),
				);

				Discard::Ack::Fn(Reason::New("Tree:RevealForwarded"))
			},

			// Tree view UI interaction events forwarded from Sky -> Mountain ->
			// Cocoon. Sky emits these when the VS Code workbench fires
			// treeView.onDidChangeSelection, onDidCollapseElement,
			// onDidExpandElement, onDidChangeVisibility.
			Store::Foundation::Vocabulary::IPC::Tree::Selection_Changed::Const
			| Store::Foundation::Vocabulary::IPC::Tree::Collapse_Element::Const
			| Store::Foundation::Vocabulary::IPC::Tree::Expand_Element::Const
			| Store::Foundation::Vocabulary::IPC::Tree::Visibility_Changed::Const => {
				let Payload = ArgVal(&Arguments, 0);

				let Method = match command.as_str() {
					Store::Foundation::Vocabulary::IPC::Tree::Selection_Changed::Const => "$treeView:selectionChanged",

					Store::Foundation::Vocabulary::IPC::Tree::Collapse_Element::Const => "$treeView:collapseElement",

					Store::Foundation::Vocabulary::IPC::Tree::Expand_Element::Const => "$treeView:expandElement",

					_ => "$treeView:visibilityChanged",
				};

				// Mirror visibility state into ApplicationState so native
				// queries (sky:replay-events, treeView.visible getter) read
				// the current value without a Cocoon round-trip.
				match command.as_str() {
					Store::Foundation::Vocabulary::IPC::Tree::Visibility_Changed::Const => {
						match (
							M!(Payload |> Key("viewId") |> Texted),

							M!(Payload |> Key("visible") |> Flagged),
						) {
							(Some(ViewID), Some(Visible)) => {
								#[cfg(not(feature = "ReactorSurfaceState"))]
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible);

								#[cfg(feature = "ReactorSurfaceState")]
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible)
									.await;
							},

							_ => {},
						}
					},

					_ => {},
				}

				// Mirror per-item expansion and selection into ApplicationState
				// so native queries read the current state without a Cocoon
				// round-trip (upstream ExtHostTreeViews tracks both).
				match command.as_str() {
					Store::Foundation::Vocabulary::IPC::Tree::Expand_Element::Const
					| Store::Foundation::Vocabulary::IPC::Tree::Collapse_Element::Const => {
						let ViewID = M!(Payload |> Key("viewId") |> Texted);

						let Handle =
							M!(Payload |> Key("elementHandle") |> Texted);

						let Expanded = M!(Payload |> Key("expanded") |> Flagged)
							.unwrap_or(
								command.as_str()
									== Store::Foundation::Vocabulary::IPC::Tree::Expand_Element::Const,
							);

						if let (Some(ViewID), Some(Handle)) = (ViewID, Handle) {
							#[cfg(not(feature = "ReactorSurfaceState"))]
							RunTime
								.Environment
								.ApplicationState
								.Feature
								.TreeViews
								.SetExpanded(ViewID, Handle, Expanded);

							#[cfg(feature = "ReactorSurfaceState")]
							RunTime
								.Environment
								.ApplicationState
								.Feature
								.TreeViews
								.SetExpanded(ViewID, Handle, Expanded)
								.await;
						}
					},

					Store::Foundation::Vocabulary::IPC::Tree::Selection_Changed::Const => {
						let ViewID = M!(Payload |> Key("viewId") |> Texted);

						let Selected:Vec<String> =
							M!(Payload |> Key("selectedHandles") |> Listed)
								.or_else(|| {
									M!(Payload |> Key("selection") |> Listed)
								})
								.unwrap_or_default()
								.into_iter()
								.filter_map(|Item| {
									Item.as_str().map(str::to_string)
								})
								.collect();

						if let Some(ViewID) = ViewID {
							#[cfg(not(feature = "ReactorSurfaceState"))]
							RunTime
								.Environment
								.ApplicationState
								.Feature
								.TreeViews
								.SetSelection(ViewID, Selected);

							#[cfg(feature = "ReactorSurfaceState")]
							RunTime
								.Environment
								.ApplicationState
								.Feature
								.TreeViews
								.SetSelection(ViewID, Selected)
								.await;
						}
					},

					_ => {},
				}

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					match Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),

						Method.to_string(),

						Payload,
					)
					.await
					{
						Ok(()) => {},
						Err(E) => {
							dev_log!(
								"ipc",

								"warn: [tree] Cocoon notify {} failed: {:?}",

								Method,

								E
							)
						},
					}
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Tree:EventForwarded"))
			},

			// SkyBridge event replay - delegated to atomic handler.
			"sky:replay-events" => {
				SkyReplayEvents(ApplicationHandle.clone(), RunTime.clone())
					.await
			},

			// `sky:comments:snapshot` - Sky's comment bridge asks for the full
			// current comment state on install and on `cel:services-ready` so
			// its mirror starts populated (`CommentLoaded` -> `Synced`). The
			// reply is `{ controllers, threads, activeThread }`, the same shape
			// as Sky's `__CEL_COMMENTS_SEED__`/`cel:comments:seed` seed, built
			// from `ServiceState.{CommentControllers,CommentThreads,
			// CommentingRanges}` by `CommentsProvider::CommentsSnapshot::Fn`.
			"sky:comments:snapshot" => Ok(
				crate::Environment::CommentsProvider::CommentsSnapshot::Fn(
					&RunTime.Environment,
				),
			),

			// `sky:notebook:closed` - Sky closed a notebook editor. Run the
			// MainThreadNotebooks close effect so the document, its editors
			// and its executions are evicted and the ext host receives the
			// removedDocuments/removedEditors delta.
			"sky:notebook:closed" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let URIValue = if !Direct.is_empty() {
					json!(Direct)
				} else {
					Arguments
						.first()
						.and_then(|Item| Item.get("uri"))
						.cloned()
						.unwrap_or(Value::Null)
				};

				if !URIValue.is_null() {
					M!(crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::CloseNotebook::Fn(
						&RunTime,

						json!([{ "uri": URIValue }]),
					)
					.await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainNotebookCloseEffectFailed,

							"sky:notebook:closed effect failed: {}",

							Error;

							"error" => Error,

							"method" => "sky:notebook:closed"
						)));
				}

				Discard::Ack::Fn(Reason::New("Sky:NotebookClosed"))
			},

			// `sky:notebook:provideKernelSourceActions` - Sky asks Mountain to
			// pull the kernel source actions for one provider handle through
			// `ExtHostNotebookKernels$provideKernelSourceActions`; returns the
			// action DTO array and caches it in `Notebooks.KernelSourceActions`.
			"sky:notebook:provideKernelSourceActions" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let Handle = if Handle.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("handle"))
						.and_then(|Handle| {
							Handle.as_str().map(str::to_string).or_else(
								|| {
									Handle
										.as_u64()
										.map(|Each| Each.to_string())
								},
							)
						})
						.unwrap_or_default()
				} else {
					Handle
				};

				if Handle.is_empty() {
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideKernelSourceActions::Fn(
						&RunTime,

						&Handle,
					)
					.await
				}
			},

			// `sky:notebook:provideVariables` - Sky asks Mountain to pull
			// notebook variables for one kernel handle; the ext host streams
			// each variable back through `receiveVariable` and the reply
			// carries the variables received for the request.
			"sky:notebook:provideVariables" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let RequestID = ArgStringOr(&Arguments, 1, "");

				let NotebookURI = Arguments
					.get(2)
					.cloned()
					.filter(|Value| !Value.is_null())
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Item| {
								Item.get("notebookURI").or_else(|| Item.get("notebookUri")).cloned()
							})
					})
					.unwrap_or(Value::Null);

				let ParentID =
					Arguments.get(3).cloned().unwrap_or(Value::Null);

				let Kind = ArgStringOr(&Arguments, 4, "named");

				let Start = Arguments
					.get(5)
					.and_then(Value::as_u64)
					.unwrap_or(0);

				if Handle.is_empty()

					|| RequestID.is_empty()

					|| NotebookURI.is_null()

				{
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideVariables::Fn(
						&RunTime,

						&Handle,

						&RequestID,

						NotebookURI,

						ParentID,

						if Kind.is_empty() {
							"named"
						} else {
							Kind.as_str()
						},

						Start,
					)
					.await
				}
			},

			// `sky:notebook:postRendererMessage` - Sky's notebook renderer
			// posts a message to an extension; Mountain forwards it through
			// `ExtHostNotebookRenderers$postRendererMessage(editorId,
			// rendererId, message)`.
			"sky:notebook:postRendererMessage" => {
				let EditorID = ArgStringOr(&Arguments, 0, "");

				let RendererID = ArgStringOr(&Arguments, 1, "");

				let Message = ArgVal(&Arguments, 2);

				if EditorID.is_empty() && RendererID.is_empty() {
					Discard::Ack::Fn(Reason::New(
						"Sky:NotebookPostRendererMessage",
					))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PostRendererMessage::Fn(
						&RunTime,

						&EditorID,

						&RendererID,

						Message,
					)
					.await
				}
			},

			// `sky:test:refresh` - Sky's Testing adapter asks Mountain to
			// refresh a test controller. `Testing::QualityTesting::RefreshTestController`
			// records the reverse state, reverse-calls Cocoon
			// `test.refreshTests` and emits `sky://test/payload`; a native
			// (sidecar-less) controller reports an explicit unsupported state.
			"sky:test:refresh" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let ControllerID = if Direct.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("controllerID"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				} else {
					Direct
				};

				if ControllerID.is_empty() {
					Err(
						"sky:test:refresh requires a controllerID".to_string()
					)
				} else {
					match Common::Testing::QualityTesting::RefreshTestController(
						&*RunTime.Environment,

						ControllerID,
					)
					.await
					{
						Ok(_) => Ok(json!(true)),

						Err(Error) => {
							Err(format!("test refresh failed: {:?}", Error))
						},
					}
				}
			},

			// `editor.revealRange` - sky-side shortcut to scroll Monaco to a
			// range. Extensions can also call this via `Context.SendToMountain`
			// (gRPC Track Effect path). This IPC arm lets Wind call it directly
			// without gRPC.
			Store::Foundation::Vocabulary::IPC::Editor::Reveal_Range::Const | Store::Foundation::Vocabulary::IPC::Window::Reveal_Range::Const => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://editor/revealRange", &Payload);

				Discard::Ack::Fn(Reason::New("Editor:RevealRangeForwarded"))
			},

			// =====================================================================
			// Sky -> Mountain editor state pushes
			// =====================================================================

			// Sky pushes current selection whenever the user changes cursor
			// position. Mountain stores it and forwards to Cocoon so
			// `activeTextEditor.selection` and `onDidChangeTextEditorSelection`
			// stay live.
			"sky:editor:selectionChanged" => {
				let URI = M!(Arguments
					|> First
					|> Child("uri")
					|> Texted
					|> Default)
				.to_string();

				let Selections = M!(Arguments
					|> First
					|> Child("selections")
					|> Clone
					|> Or(Value::Array(Vec::new())));

				dev_log!("model", "[SelectionChanged] uri={}", URI);

				// Store on workspace state
				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				let ViewColumn = M!(Arguments
					|> First
					|> Child("viewColumn")
					|> Numbered
					|> Or(1));

				// Forward to Cocoon - include viewColumn so extensions
				// calling `activeTextEditor.viewColumn` see the correct
				// pane number in split-editor layouts.
				let Payload = json!({ "uri": URI, "selections": Selections, "viewColumn": ViewColumn });

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeTextEditorSelection".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:SelectionForwarded"))
			},

			// Sky sends model content changes (debounced) so Cocoon's
			// DocumentContentCache stays in sync with what the user is typing.
			// This enables LSP-backed diagnostics, completions, hover to see
			// up-to-date content without waiting for a file save.
			//
			// Incremental `changes` / `batches` are preferred so a keystroke
			// burst does not ship the whole document; full `content` remains
			// accepted for first flushes and error fallbacks.
			"sky:model:contentChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URI.is_empty() {
					false => {
						let Version = M!(Payload
							|> Key("version")
							|> Signed
							|> Or(1));

						match ParseModelChangeBatches(&Payload, Version) {
							Some(Batches) => {
								let mut AppliedAny = false;

								let mut UpdateBatches = |_:&str,
								                         Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO| {
									for (BatchVersion, Changes) in &Batches {
										let ZeroBased =
											ToZeroBasedModelChanges(Changes);

										match Document.ApplyChanges(
											*BatchVersion,
											&ZeroBased,

											true,
										) {
											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::DocumentStateDTOApplyOutcome::Applied) => {
												AppliedAny = true;
											}

											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::DocumentStateDTOApplyOutcome::Stale) => {
												dev_log!(
													"model",

													"warn: [sky:model:contentChanged] stale batch v{} for {}",

													BatchVersion,

													URI
												);
											}

											Err(Error) => {
												dev_log!(
													"model",

													"error: [sky:model:contentChanged] delta apply failed for {}: {:?}",

													URI,

													Error
												);
											}
										}
									}

									if AppliedAny {
										if Version > Document.Version {
											Document.Version = Version;
										}

										Document.IsDirty = true;
									}

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateBatches(Key.as_str(), Document)
									});

								#[cfg(feature = "ReactorDocuments")]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateBatches)
									.await;

								let IsDirty = match Tracked {
									Some(IsDirty) => IsDirty,

									None => {
										// Mountain does not track this URI,
										// but Cocoon may; still forward.
										AppliedAny = true;

										ContentChangedIsDirty(None)
									},
								};

								match AppliedAny {
									true => {
										let Events:Vec<Value> = Batches
											.iter()
											.map(|(BatchVersion, Changes)| {
												json!([
													{ "external": URI.clone(), "$mid": 1 },

													ContentDeltaEventData(
														json!(Changes),

														*BatchVersion,
														IsDirty
													)
												])
											})
											.collect();

										Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
											// Send in order: later batches'
											// ranges assume earlier ones
											// applied to Cocoon's model.
											for Event in Events {
												NotifyCocoon!(
													"cocoon-main".to_string(),

													"$acceptModelChanged".to_string(),

													Event
												);
											}
										}).expect("Hosted::Execution spawn requires a Tokio runtime");
									}

									false => {
										dev_log!(
											"model",

											"warn: [sky:model:contentChanged] ignored stale delta for {} at version {}",

											URI,

											Version
										);
									},
								}
							}

							None => {
								let Content = M!(Payload
									|> Key("content")
									|> Texted
									|> Or("")
									|> Genic);

								// Update in-memory document state. The dirty flag
								// Cocoon is told comes from that state, not a
								// literal.
								let mut UpdateContent = |_:&str,
								                         Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO| {
									Document.Version = Version;

									Document.Lines.clear();

									Document.Lines.extend(
										Content.lines().map(str::to_owned),
									);

									Document.IsDirty = true;

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateContent(Key.as_str(), Document)
									})
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								#[cfg(feature = "ReactorDocuments")]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateContent)
									.await
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								// Notify Cocoon so onDidChangeTextDocument fires in
								// extensions.
								let Payload2 = json!([
									{ "external": URI.clone(), "$mid": 1 },

									ContentReplacedEventData(
										&Content,

										Version,

										IsDirty
									)
								]);

								Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									NotifyCocoon!(
										"cocoon-main".to_string(),

										"$acceptModelChanged".to_string(),

										Payload2
									);
								}).expect("Hosted::Execution spawn requires a Tokio runtime");
							},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ModelContentForwarded"))
			},

			"sky:editor:activeChanged" => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				dev_log!("model", "[ActiveEditorChanged] uri={}", URI);

				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				// Canonical renderer event (SkyEvent.EditorActiveChanged)
				// so Wind's Editor layer tracks the
				// active editor.
				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://editor/active-changed", Payload.clone());

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeActiveTextEditor".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				// Fire onLanguage:<id> activation event for the newly
				// active editor so extensions that gate on the language
				// type (e.g. Rust Analyzer, ESLint, Prettier) activate
				// without needing an explicit `$activateByEvent` call from
				// the workbench. The languageID is looked up from the
				// in-memory document registry; unknown URIs are skipped.
				match URI.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.Documents
							.Get(&URI)
							.map(|Document| Document.LanguageIdentifier.clone())

						{
							Some(LanguageID) => {
								match LanguageID.is_empty()

									|| LanguageID == "plaintext"
								{
									true => {},

									false => {
										dev_log!(
											"extensions",

											"onLanguage:{} activation for \
											 uri={}",
											LanguageID,

											URI
										);

										NotifyCocoon!(
												"cocoon-main".to_string(),

												"$activateByEvent".to_string(),

												json!({ "activationEvent": format!("onLanguage:{}", LanguageID) })
											);
									},
								}
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ActiveEditorForwarded"))
			},

			// Sky-detected visible-editors change. Forwarded by
			// `Bridge/InstallEditorOperations.ts` whenever
			// `IEditorService.onDidVisibleEditorsChange` fires. Payload:
			// `{ uris: string[] }` (the URIs of editors currently visible
			// in any group). Mountain fans to Cocoon as
			// `$acceptVisibleEditorsChanged` so
			// `vscode.window.onDidChangeVisibleTextEditors` subscribers
			// receive the change. Without this, linters that clear
			// diagnostics on close (rust-analyzer, ESLint) leave stale
			// markers when the user navigates between files.
			"sky:editor:visibleChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleEditorsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleEditorsForwarded"))
			},

			// Sky-detected tab-model snapshot. Forwarded whenever any
			// `IEditorGroupsService` group's model mutates (open / close /
			// move / activate / pin / dirty / split). Payload: `{ groups: [{
			// id, isActive, viewColumn, tabs: [{ id, label, uri, isActive,
			// isDirty, isPinned, isPreview, input }] }] }` (`viewColumn`
			// 1-based; `input` is the vanilla `AnyInputDTO` descriptor).
			// Mountain normalizes it and diffs it against the mirrored tab
			// model: tab changes become `$acceptTabOperation` (open / close /
			// move / update per tab, ext-host `onDidChangeTabs`), group-level
			// changes become `$acceptTabGroupUpdate` for the changed group
			// only (ext-host `onDidChangeTabGroups`), and only a group-set or
			// order change (or the first snapshot) sends the full
			// `$acceptTabsChanged` resync. The mirror in
			// `Feature.MainThread.Editors` keeps stable Sky tab ids across
			// snapshots, moves and updates. There is no ext-host
			// `closeTab`/`closeGroup`/`moveTab` mirror writer: the generated
			// MainThread ownership gate refused those wire methods (the stock
			// renderer owns the tab close flow), so this snapshot diff is the
			// only mirror writer; a tab missing from the snapshot closes with
			// `TAB_CLOSE`, and one that reappears opens with `TAB_OPEN`.
			"sky:editor:tabsChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let Groups = NormalizeSkyTabGroups(&Payload);

				let State = &RunTime
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Notifications = ApplySkyTabSnapshot(State, &Groups);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						for (Method, Body) in Notifications {
							NotifyCocoon!(
								"cocoon-main".to_string(),

								Method,

								Body
							);
						}
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:TabsForwarded"))
			},

			// Monaco scroll-driven visible-range change. Sky debounces
			// to ~60 ms before forwarding. Payload: `{ uri, viewColumn,
			// visibleRanges }`. Fans to Cocoon as
			// `$acceptVisibleRangesChanged` so
			// `vscode.window.onDidChangeTextEditorVisibleRanges`
			// subscribers (code lens, lazy-load gutter contributions)
			// see scroll changes without the workbench-level event
			// loop.
			"sky:editor:visibleRangesChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleRangesChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleRangesForwarded"))
			},

			// Monaco config-driven editor-option change (tab size,
			// insert-spaces, word-wrap, line numbers, etc.). Sky
			// forwards the resolved option set. Fans to Cocoon as
			// `$acceptTextEditorOptionsChanged` so
			// `vscode.window.onDidChangeTextEditorOptions` subscribers
			// fire. Most extensions only care about tab-size /
			// insert-spaces; the full Monaco change-set is included
			// so future consumers can read whatever they need.
			"sky:editor:optionsChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorOptionsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:OptionsForwarded"))
			},

			// `sky:editor:diffInformationChanged` - Sky detects when the
			// active editor pane is a diff editor and Monaco's
			// `onDidUpdateDiff` fires. Payload:
			//   `{ modifiedUri, originalUri, changes: LineChange[] }`.
			// Fans to Cocoon as `$acceptTextEditorDiffInformationChanged`
			// so subscribers of
			// `vscode.window.onDidChangeTextEditorDiffInformation` fire.
			// Quick-diff diff-information providers are owned by stock
			// `MainThreadQuickDiff` (`$createSourceControlDiffInformation`
			// subscribes the workbench `IQuickDiffModelService` and sends
			// `ExtHostQuickDiff$acceptSourceControlDiffInformation` itself);
			// Mountain keeps no parallel quick-diff handle registry.
			"sky:editor:diffInformationChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorDiffInformationChanged"
								.to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:DiffInformationForwarded"))
			},

			// `sky:editor:viewColumnChanged` - Sky detects when an editor
			// is moved between editor groups (split-view shuffle,
			// drag-and-drop tab, `View: Move Editor to Group`) via
			// per-group `onDidMoveEditor`. Payload: `{ uri, viewColumn }`
			// where viewColumn is 1-based. Fans to Cocoon as
			// `$acceptTextEditorViewColumnChanged` so subscribers of
			// `vscode.window.onDidChangeTextEditorViewColumn` fire.
			"sky:editor:viewColumnChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorViewColumnChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:ViewColumnForwarded"))
			},

			// =====================================================================
			// Language features (Mountain provider registry)
			// =====================================================================
			// Inline completions and cancellation use Mountain's native
			// provider registry. Every other provider call (`language:provide*`,
			// `language:prepare*`, the hierarchy traversals and the
			// resolve/release lifecycle) is routed by
			// `LanguageFeatures::Routing::Route::Fn` below from the generated
			// `LanguageFeatureChannels::Const` key table; no hierarchy or linked
			// editing call forwards to Cocoon outside that single route. Sky
			// Bridge inline completion request: Sky's Monaco
			// InlineCompletionsProvider
			// calls this when the editor requests ghost text for a cursor
			// position. Uses the public LanguageFeatureProviderRegistry trait
			// to call the same pipeline as Mountain's own gRPC
			// ProvideInlineCompletionItems handler.
			Store::Foundation::Vocabulary::IPC::Language::Provide_Inline_Completions::Const => {
				let Payload = ArgVal(&Arguments, 0);

				let URIStr =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URIStr.is_empty() {
					true => Ok(json!({ "items": [] })),

					false => {
						let Line = M!(Payload
							|> Key("position")
							|> Child("line")
							|> Numbered
							|> Default)

							as i64;

						let Character = M!(Payload
							|> Key("position")
							|> Child("character")
							|> Numbered
							|> Default)

							as i64;

						let Context = M!(Payload
							|> Key("context")
							|> Clone
							|> Or(json!({ "triggerKind": 0 })));

						match url::Url::parse(&URIStr) {
							Ok(URI) => {
								let Position = Position::DTOPosition {
									LineNumber:Line as u32,

									Column:Character as u32,
								};

								match RunTime
									.Environment
									.ProvideInlineCompletionItems(
										URI, Position, Context,
									)
									.await
								{
									Ok(Some(Result)) => {
										// Forward the whole annotated reply so Sky
										// receives the list-level `pid`, `commands`,
										// `enableForwardStability`,
										// `suppressSuggestions` and `_providerHandle`
										// fields, not only the items.
										Ok(match Result {
											Value::Object(_) => Result,

											Value::Array(Items) => {
												json!({ "items": Items })
											},

											_ => json!({ "items": [] }),
										})
									},

									Ok(None) => Ok(json!({ "items": [] })),

									Err(Error) => {
										dev_log!(
											"ipc",

											"warn: language:\
											 provideInlineCompletions error: \
											 {}",
											Error
										);

										Ok(json!({ "items": [] }))
									},
								}
							},

							Err(_) => Ok(json!({ "items": [] })),
						}
					},
				}
			},

			// Renderer-side cancellation: Wind/Sky sends a request id when
			// the user types away or scrolls, so Mountain flips the
			// matching watch sender to cancel the in-flight provider
			// forward instead of computing a result nobody is waiting for.
			// Sky's language-feature and inline-completion bridges send
			// `{ requestId }` (the same key `LanguageFeatures::Payload::
			// RequestIDOf` binds around a provider forward); read that exact
			// key so the cancellation matches the registered watch sender.
			Store::Foundation::Vocabulary::IPC::Language::Cancel_Request::Const => {
				let RequestID = M!(Arguments
					|> First
					|> Child("requestId")
					|> Texted
					|> Default);

				dev_log!("language", "[cancelRequest] requestId={}", RequestID);

				match RequestID.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorProviders"))]
						let Cancelled = RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.remove(RequestID);

						#[cfg(feature = "ReactorProviders")]
						let Cancelled = RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.Take(RequestID.to_string())
							.await;

						match Cancelled {
							Some(Sender) => {
								// swallow-policy: justified: request waiter receiver already dropped is an expected failure
								let _ = Sender.send(true);

								dev_log!(
									"language",

									"[cancelRequest] cancelled requestId={}",

									RequestID
								);
							},

							None => {
								dev_log!(
									"language",

									"[cancelRequest] requestId={} not found",

									RequestID
								);
							},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Language:CancellationAcknowledged"))
			},

			Store::Foundation::Vocabulary::IPC::Language::Get_Languages::Const | Store::Foundation::Vocabulary::IPC::Languages::Get_Languages::Const => {
				// Builtin baseline merged with every
				// `contributes.languages` id from the
				// scanned extensions, so the language picker /
				// `vscode.languages.getLanguages()` reflects what's
				// actually installed instead of a
				// frozen 14-entry list.
				let mut Languages:Vec<String> = [
					"plaintext",

					"typescript",

					"javascript",

					"rust",

					"python",

					"go",

					"java",

					"cpp",

					"c",

					"html",

					"css",

					"json",

					"yaml",

					"markdown",
				]
				.iter()
				.map(|S| (*S).to_string())
				.collect();

				let Extensions = RunTime
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions
					.ScannedExtensions
					.range_cloned::<String, _>(..)
					.collect::<BBTreeMap<_, _>>();

				for Extension in Extensions.values() {
					match Extension
						.Contributes
						.as_ref()
						.and_then(|C| M!(C |> Key("languages") |> Listed))

					{
						Some(Contributed) => {
							for Entry in Contributed {
								match M!(Entry |> Key("id") |> Texted) {
									Some(ID) => {
										Languages.push(ID.to_string());
									},

									None => {},
								}
							}
						},

						None => {},
					}
				}

				Languages.sort();

				Languages.dedup();

				Ok(json!(Languages))
			},

			Store::Foundation::Vocabulary::IPC::Languages::Get_All::Const => {
				dev_log!("extensions", "languages: {} (→ Cocoon)", command);

				let Payload =
					Arguments.into_iter().next().unwrap_or(Value::Null);

				// Skip the 3-second blocking wait at boot. If Cocoon isn't
				// connected yet, return an empty fallback immediately so
				// the tokenizer doesn't stall the
				// worker for up to 3 s on first
				// editor open. The workbench retries on the next keystroke.
				// NOTE: must be an if/else expression, not `return
				// Ok(...)`. A bare `return` inside this
				// match arm exits the enclosing
				// async block (not just the arm), changing the block's
				// inferred return type from `()` to
				// `Result<Value, _>` and breaking
				// Scheduler::Submit's Output = () bound.
				if !Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
					Ok(Value::Array(Vec::new()))
				} else {
					Ok(Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						5_000,
					)
					.await
					.unwrap_or(Value::Array(Vec::new())))
				}
			},

			// `languages:getEncodedLanguageId` is answered natively from the
			// same sorted language list `Languages.GetAll` exposes, so the
			// renderer always receives a numeric id instead of the empty-array
			// Cocoon fallback.
			Store::Foundation::Vocabulary::IPC::Languages::Get_Encoded_Language_ID::Const => {
				let Payload = ArgVal(&Arguments, 0);

				let LanguageID = match &Payload {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("languageId")
						.or_else(|| Object.get("language"))
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => String::new(),
				};

				RunTime
					.Environment
					.GetEncodedLanguageID(LanguageID)
					.await
					.map(|Encoded| json!(Encoded))
					.map_err(|Error| Error.to_string())
			},

			// =====================================================================
			// Sky language-feature bridge - provider trait dispatch
			// =====================================================================
			// Monaco language-feature providers registered by
			// `Sky/Bridge/InstallLanguageFeatures.ts` call these channels.
			// Each one resolves the registered Cocoon provider handle and
			// forwards through `Environment::LanguageFeatureProvider`; the
			// handler binds the payload's request id for
			// `language:cancelRequest`.
			// Call hierarchy, type hierarchy and linked editing ranges are
			// matched by `LanguageFeatures::Routing::Matches::Fn` above from the
			// generated `LanguageFeatureChannels::Const` key table and served by
			// `LanguageFeatures::Routing::Route::Fn`; no duplicate Cocoon
			// forward arm remains here.
			command if LanguageFeatures::Routing::Matches::Fn(command) => {
				LanguageFeatures::Routing::Route::Fn(RunTime.clone(), command, &Arguments)
					.await
			},

			// =====================================================================
			// SCM - Mountain-native reads; mutations forwarded to Cocoon
			// =====================================================================

			// SCM providers are owned by the stock renderer `MainThreadSCM`;
			// Mountain keeps no provider mirror and reports an empty list.
			Store::Foundation::Vocabulary::IPC::SCM::Get_Source_Controls::Const => {
				Ok(json!([]))
			},

			// SCM selection is owned by the stock renderer; the legacy
			// `scm:setActiveProvider` wire is a typed Disabled row
			// (`RendererOwnedSelection`) and Mountain keeps no provider mirror.
			Store::Foundation::Vocabulary::IPC::SCM::Create_Source_Control::Const => {
				forward_to_cocoon!("scm", command, Arguments)
			},

			// =====================================================================
			// Debug - native state/provider queries + Cocoon relay fallback
			// =====================================================================
			// The Debug router owns the colon and Grove dot debug methods
			// (`debug:*` / `debug.*`) so the provider store, session state and
			// breakpoint fan-out are shared instead of duplicated per arm.
			command if command.starts_with("debug:") || command.starts_with("debug.") => {
				match Debug::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments.clone(),
				)
				.await
				{
					Some(Result) => Result,

					None => forward_to_cocoon!("debug", command, Arguments),
				}
			},

			// =====================================================================
			// Authentication - served natively through Authentication::ContractAuthentication
			// =====================================================================
			// The four `auth:*` wires are provider-relay requests: they answer
			// from the Mountain session registry and reverse-call the registered
			// extension provider (`ExtHostAuthentication$*`) when needed. No
			// auth wire is forwarded to Cocoon (Cocoon has no `auth:*` route).
			Store::Foundation::Vocabulary::IPC::Auth::Get_Sessions::Const | Store::Foundation::Vocabulary::IPC::Auth::Create_Session::Const
			| Store::Foundation::Vocabulary::IPC::Auth::Remove_Session::Const | Store::Foundation::Vocabulary::IPC::Auth::Validate_Token::Const => {
				crate::Track::Effect::CreateEffectForRequest::Authentication::Wire::Fn(
					&command,

					&Arguments,

					RunTime.Environment.as_ref(),
				)
				.await
			},

			// Unknown-command fallback.
			// When `TierIPC` is `NodeDeferred` or `Node`, forward unknown
			// commands to Cocoon's Node.js runtime via gRPC and answer `null`
			// if Cocoon rejects them. Otherwise report a registered channel
			// without a dispatch arm as unimplemented, and an unregistered
			// command as unknown.
			},

			Fallback: 'ReactorCoverageFallback: {
				// Opt-in runtime coverage proactor. Reached only for commands
				// that matched no native arm above; `None` keeps the existing
				// NodeDeferred/unhandled fallback unchanged. With the feature
				// off this block is absent and the label is inert.
				#[cfg(feature = "ReactorCoverage")]
				{
					let CoverageOutcome = {
						#[cfg(feature = "ReactorObservation")]
						{
							crate::IPC::ReactorObservation::Invocation::Scope(
								DispatchObservationToken.clone(),

								crate::IPC::ReactorCoverage::Dispatch::Fallback::Fn(
									&command,

									&Arguments,

									&RunTime,

									&ApplicationHandle,
								),
							)
							.await
						}

						#[cfg(not(feature = "ReactorObservation"))]
						{
							crate::IPC::ReactorCoverage::Dispatch::Fallback::Fn(
								&command,

								&Arguments,

								&RunTime,

								&ApplicationHandle,
							)
							.await
						}
					};

					if let Some(Result) = CoverageOutcome {
						break 'ReactorCoverageFallback Result;
					}
				}

				use std::{str::FromStr, sync::OnceLock};

				// Deferral is resolved once and cached through the generated
				// FeatureCore capability query: a runtime `TierIPC` override
				// wins, else the selected profile's resolved `IPC` capability,
				// else `Mountain`. This runs per unknown command and env
				// lookup is a syscall.
				static TierIPCCache:OnceLock<String> = OnceLock::new();

				let TierIPC:&str = TierIPCCache.get_or_init(|| {
					crate::Generated_FeatureCore::Runtime::Capability::Resolve("IPC")
						.unwrap_or_else(|| "Mountain".into())
				});

				let ShouldDefer =
					TierIPC == "NodeDeferred" || TierIPC == "Node";

				if ShouldDefer {
					// Forward to Cocoon via cocoon:request bridge.
					// Cocoon's RequestRoutingHandler + extension namespaces
					// cover language:*, scm:*, debug:*, tasks:*, auth:*,
					// etc.
					let Payload = Utilities::Wire::CocoonPayload::Fn(Arguments);

					dev_log!("ipc", "deferred → Cocoon: {}", command);

					// swallow-policy: justified: WaitForClientConnection answers whether the client connected; not a failure
					let _ = Vine::Client::Connection::WaitForClientConnection::Fn(
						"cocoon-main",

						3000,
					)
					.await;

					match Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						15_000,
					)
					.await
					{
						Ok(Response) => Ok(Response),

						Err(CocoonError) => {
							#[cfg(feature = "ReactorCoverage")]
							{
								crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Deferred::Rejected(
									&command,

									TierIPC,

									&CocoonError,
								)
							}

							#[cfg(not(feature = "ReactorCoverage"))]
							{
								dev_log!(
									"ipc",

									"warn: [NodeDeferred] {} deferred but Cocoon \
									 rejected: {:?}",
									command,

									CocoonError
								);

								Discard::Ack::Fn(Reason::New(
									"CocoonDeferredRejected",
								))
							}
						},
					}
				} else {
					match Common::IPC::Channel::Enum::from_str(&command)

					{
						Ok(KnownChannel) => {
							dev_log!(
								"ipc",

								"error: [WindServiceHandlers] Channel {:?} is \
								 registered but has no dispatch arm",
								KnownChannel
							);

							Err(format!(
								"IPC channel registered but unimplemented: {}",

								command
							))
						},

						Err(_) => {
							dev_log!(
								"ipc",

								"error: [WindServiceHandlers] Unknown IPC \
								 command: {}",
								command
							);

							Err(format!("Unknown IPC command: {}", command))
						},
					}
				}
			},
	}
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::ConfigurationInspector as _,
		Provider::ConfigurationProvider as _,
	},
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
	FileSystem::{Reader, Writer},
	IPC::SkyEvent,
	LanguageFeature::{DTO::Position, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
};

use Sky::Fn::Fn as SkyReplayEvents;

use TreeView::Query::Fn::Fn as TreeGetChildren;

use Update::{
	ApplySpecificUpdate::Fn as UpdateApplySpecificUpdate,
	ApplyUpdate::Fn as UpdateApplyUpdate,
	CheckForUpdates::Fn as UpdateCheckForUpdates,
	DownloadUpdate::Fn as UpdateDownloadUpdate,
	GetInitialState::Fn as UpdateGetInitialState,
	IsLatestVersion::Fn as UpdateIsLatestVersion,
	QuitAndInstall::Fn as UpdateQuitAndInstall,
};

use Commands::{Execute::Fn as CommandsExecute, GetAll::Fn as CommandsGetAll};

use Encryption::{Decrypt::Fn as Decrypt, Encrypt::Fn as Encrypt};

use Extensions::{
	ExtensionsGet::Fn as ExtensionsGet,
	ExtensionsGetAll::Fn as ExtensionsGetAll,
	ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
	ExtensionsIsActive::Fn as ExtensionsIsActive,
};

use FileSystem::{
	Managed::{
		Read::{
			FileReadBinary::Fn as FileReadBinary,
		},
		Write::{
			FileWriteBinary::Fn as FileWriteBinary,
		},
	},
	Native::{
		Descriptor::{
			FileCloseFd::Fn as FileCloseFd,
			FileOpenFd::Dispatch::Fn::Fn as FileOpenFd,
			FileReadFd::Fn as FileReadFd,
			FileRenameAtomic::Fn as FileRenameAtomic,
			FileWriteFd::Fn::Fn as FileWriteFd,
		},
		File::{
			FileCloneNative::Fn as FileCloneNative,
			FileDeleteNative::Fn as FileDeleteNative,
			FileExistsNative::Fn as FileExistsNative,
			FileMkdirNative::Fn as FileMkdirNative,
			FileReaddirNative::Fn as FileReaddirNative,
			FileReadNative::Fn as FileReadNative,
			FileRealpath::Fn as FileRealpath,
			FileRenameNative::Fn as FileRenameNative,
			FileStatNative::Fn as FileStatNative,
			FileUnwatch::Fn as FileUnwatch,
			FileWatch::Fn::Fn as FileWatch,
			FileWriteNative::Fn as FileWriteNative,
		},
	},
};

use crate::Environment::Workspace::ConfigurationProvider::UpdateValue::{
	CaptureSavedConfiguration::Fn as CaptureSavedConfiguration,
	NotifySavedConfiguration::Fn as NotifySavedConfiguration,
	PendingFdConfigurationSave::{
		Record as RecordPendingFdConfigurationSave,
		Take as TakePendingFdConfigurationSave,
	},
};


use NativeHost::{
	Clipboard::{
		ClipboardHas::Fn as NativeHasClipboard,
		ClipboardReadBuffer::Fn as NativeReadClipboardBuffer,
		ClipboardReadFindText::Fn as NativeReadClipboardFindText,
		ClipboardReadImage::Fn as NativeReadImage,
		ClipboardReadText::Fn as NativeReadClipboardText,
		ClipboardTriggerPaste::Fn as NativeTriggerPaste,
		ClipboardWriteBuffer::Fn as NativeWriteClipboardBuffer,
		ClipboardWriteFindText::Fn as NativeWriteClipboardFindText,
		ClipboardWriteText::Fn as NativeWriteClipboardText,
	},
	Host::{
		Info::{
			GetColorScheme::Fn::Fn as NativeGetColorScheme,
			GetEnvironmentPaths::Fn as NativeGetEnvironmentPaths,
			IsRunningUnderARM64Translation::Fn as NativeIsRunningUnderARM64Translation,
			OSProperties::Fn::Fn as NativeOSProperties,
			OSStatistics::Fn::Fn as NativeOSStatistics,
		},
		Process::{
			Exit::Fn as Exit,
			KillProcess::Fn as KillProcess,
			Quit::Fn as Quit,
			Relaunch::Fn as Relaunch,
			Reload::Fn::Fn as Reload,
		},
	},
	Shell::{
		Dialog::{
			PickFolder::Fn as NativePickFolder,
			ShowMessageBox::Fn as NativeShowMessageBox,
			ShowOpenDialog::Fn as NativeShowOpenDialog,
			ShowSaveDialog::Fn as NativeShowSaveDialog,
			ShowSaveDialogUI::Fn as UserInterfaceShowSaveDialog,
		},
		Install::{
			InstallShellCommand::Dispatch::Fn::Fn as InstallShellCommand,
			UninstallShellCommand::Fn::Fn as UninstallShellCommand,
		},
		Open::{
			MoveItemToTrash::Fn as NativeMoveItemToTrash,
			OpenDevTools::Fn as OpenDevTools,
			OpenExternal::Dispatch::Fn::Fn as OpenExternal,
			ShowItemInFolder::Fn as ShowItemInFolder,
			ToggleDevTools::Fn as ToggleDevTools,
		},
		Port::{
			FindFreePort::Fn as NativeFindFreePort,
		},
	},
};

use Search::{
	FindFiles::Fn as SearchFindFiles,
	FindInFiles::Fn::Fn as SearchFindInFiles,
};

use UI::{
	Decorations::{
		DecorationsClear::Fn as DecorationsClear,
		DecorationsGet::Fn as DecorationsGet,
		DecorationsGetMany::Fn as DecorationsGetMany,
		DecorationsSet::Fn as DecorationsSet,
	},
	Keybinding::{
		KeybindingAdd::Fn as KeybindingAdd,
		KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
		KeybindingGetAll::Fn as KeybindingGetAll,
		KeybindingLookup::Fn as KeybindingLookup,
		KeybindingRemove::Fn as KeybindingRemove,
		KeybindingResolve::Fn::Fn as KeybindingResolve,
	},
	Progress::{
		ProgressBegin::Fn as ProgressBegin,
		ProgressEnd::Fn as ProgressEnd,
		ProgressReport::Fn as ProgressReport,
	},
	QuickInput::{
		QuickInputShowInputBox::Fn as QuickInputShowInputBox,
		QuickInputShowQuickPick::Fn as QuickInputShowQuickPick,
	},
	Themes::{
		ThemesGetActive::Fn as ThemesGetActive,
		ThemesList::Fn as ThemesList,
		ThemesSet::Fn as ThemesSet,
	},
	WorkingCopy::{
		WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
		WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
		WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
		WorkingCopySetDirty::Fn as WorkingCopySetDirty,
	},
};

use Utilities::{
	Path::{
		ApplicationRoot::{
			Get::Fn as get_static_application_root,
			Set::Fn as set_static_application_root,
		},
		FiddeeRoot::Fn as FiddeeRoot,
		PathExtraction::{
			Fn::Fn as extract_path_from_arg,
			PercentDecode::Fn as PercentDecode,
		},
		RecentlyOpened::{
			Mutate::Fn as MutateRecentlyOpened,
			Path::Fn as RecentlyOpenedPath,
			Read::Fn as ReadRecentlyOpened,
		},
		UserdataDir::{
			Ensure::Fn as ensure_userdata_dirs,
			Get::Fn as get_userdata_base_dir,
			Set::Fn as set_userdata_base_dir,
		},
	},
	Wire::{
		ChannelPriority::Fn as ResolveChannelPriority,
		MetadataEncoding::Fn as metadata_to_istat,
	},
};

use Echo::Task::Priority::TaskPriorityEnum as EchoPriority;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{
	ArgBool::Fn as ArgBool,
	ArgBoolTrue::Fn as ArgBoolTrue,
	ArgF64::Fn as ArgF64,
	ArgI64::Fn as ArgI64,
	ArgStr::Fn as ArgStr,
	ArgString::Fn as ArgString,
	ArgStringOr::Fn as ArgStringOr,
	ArgVal::Fn as ArgVal,
	Fn::Fn as v_str,
	ReqString::Fn as ReqString,
};

use Store::Foundation::Discard::{self, Reason::DiscardReasonRow as Reason};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager};

use crate::IPC::WindServiceHandlers::{
	Editor::{
		Configuration::EnvironmentGet::Fn as EnvironmentGet,
		Model::Document::ModelUpdateContent::{
			ContentDeltaEventData::Fn as ContentDeltaEventData,
			ContentReplacedEventData::Fn as ContentReplacedEventData,
		},
		Secrets::Operations::SecretsWorkbench::Fn as SecretsWorkbench,
		Storage::{
			StorageDelete::Fn as StorageDelete,
			StorageGet::Fn as StorageGet,
			StorageGetItems::Fn as StorageGetItems,
			StorageIsUsed::Fn::Fn as StorageIsUsed,
			StorageKeys::Fn as StorageKeys,
			StorageSet::Fn as StorageSet,
			StorageUpdateItems::Fn as StorageUpdateItems,
			StorageCompareAndSwap::Fn as StorageCompareAndSwap,
		},
	},
	Workspace::{
		Keybinding::route as KeybindingRoute,
		Themes::route as ThemesRoute,
	},
};

use crate::IPC::WindServiceHandlers::{
	Dispatch::*,
	Editor::*,
	ExtensionManagement::*,
	Native::*,
	Process::*,
	Shared::*,
	SourceControl::*,
	Telemetry::*,
	UserData::*,
	Workspace::*,
};

use crate::IPC::WindServiceHandlers::GitHub::{
	AcquireAnonymousClient as GitHubAcquireAnonymousClient,
	AcquireClient as GitHubAcquireClient,
	CancelRequest as GitHubCancelRequest,
	CredentialsGetToken as GitHubCredentialsGetToken,
	CredentialsResolveClient as GitHubCredentialsResolveClient,
	ReleaseClient as GitHubReleaseClient,
	Request as GitHubRequest,
};

use crate::IPC::WindServiceHandlers::LocalTranscription::{
	Cancel as LocalTranscriptionCancel,
	GetModelStatus as LocalTranscriptionGetModelStatus,
	ImportModel as LocalTranscriptionImportModel,
	PushAudio as LocalTranscriptionPushAudio,
	Start as LocalTranscriptionStart,
	Stop as LocalTranscriptionStop,
};

use crate::IPC::WindServiceHandlers::LanguageModelEndpoint::{
	Complete as LanguageModelEndpointComplete,
	Describe as LanguageModelEndpointDescribe,
};

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::StateApplicationState as ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use super::super::super::{
	Invoke::LoggerMessage::Fn as LoggerMessage,
	Model::{
		ContentChangedIsDirty::Fn as ContentChangedIsDirty,
		ParseModelChangeBatches::Fn as ParseModelChangeBatches,
		ToZeroBasedModelChanges::Fn as ToZeroBasedModelChanges,
	},
	Tab::{
		ApplySkyTabSnapshot::Fn as ApplySkyTabSnapshot,
		NormalizeSkyTabGroups::Fn as NormalizeSkyTabGroups,
	},
	Tier::Routing::FamilyRoutesToNode::Fn as FamilyRoutesToNode,
};

use bbtree::unsync::BBTreeMap;
