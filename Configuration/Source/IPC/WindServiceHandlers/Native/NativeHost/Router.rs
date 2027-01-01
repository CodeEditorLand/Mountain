//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Router: routes nativeHost commands
//!
//! ## Contract
//!
//! - `route(ApplicationHandle, RunTime, command, Arguments) ->
//!   Option<Result<Value, String>>` (`#[Rail::gated]`): dispatches `command`
//!   through `Compositional::Lookup!` to the sibling `NativeHost` handlers
//!   (dialogs, window state, clipboard, shell, OS, power, lifecycle and
//!   devtools families), returning `Some` for a handled command and `None` for
//!   anything else.
//! - `MUST` answer `Some(Err(...))` with the text `capability Window is not
//!   compiled in this build` for window-gated commands under
//!   `#[Rail::unless("Capability/Window")]` (mechanism: `match` arm and
//!   `#[Rail::unless]` attribute).
//! - `MUST` answer `Some(Ok(Value::Null))` or a constant for acknowledged no-op
//!   and stub commands (mechanism: explicit `match` arms).
//! - The `HostMisc` platform atoms (`getMediaAccessStatus`, `getAppWindows`,
//!   `syncSystemWideKeybindings`, `windowsGetStringRegKey`,
//!   `setWindowFolderLocation`, `setWindowAssignmentContext`, `startTracing`/
//!   `stopTracing`, `profileRenderer`) forward the command arguments to
//!   `NativeHost::Host::Process::HostMisc`, which answers real platform data
//!   where available and refuses unsupported backends explicitly.
//! - `nativeHost:getCursorScreenPoint` returns the desktop cursor position in
//!   DIP screen coordinates on Windows (`GetCursorPos` divided by the `main`
//!   window's scale factor) and `{ "x": 0, "y": 0 }` on other hosts.
//! - Refuses an unknown command with `None` (mechanism: `Fallback: None`).
//!
//! ## Limits
//!
//! - Does not log every command; only arms with an explicit `dev_log!` do.
//! - Rows gated by `#[Rail::when("Capability/Window")]` are compiled only when
//!   that capability is on.

/// Routes nativeHost commands. Returns `Some(result)` for handled commands,
/// `None` otherwise.
#[Rail::gated]
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// ── Dialogs ─────────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Pick_Folder_And_Open
			| Store::Foundation::Vocabulary::IPC::Native_Host_Pick_File_And_Open
			| Store::Foundation::Vocabulary::IPC::Native_Host_Pick_File_Folder_And_Open
			| Store::Foundation::Vocabulary::IPC::Native_Host_Pick_Workspace_And_Open => {
				Some(NativeHost::Shell::Dialog::PickFolder::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Show_Open_Dialog => {
				Some(
					NativeHost::Shell::Dialog::ShowOpenDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Show_Save_Dialog => {
				Some(
					NativeHost::Shell::Dialog::ShowSaveDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Show_Message_Box => {
				Some(
					NativeHost::Shell::Dialog::ShowMessageBox::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Environment / OS info ───────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Environment_Paths => {
				Some(
					NativeHost::Host::Info::GetEnvironmentPaths::Fn(ApplicationHandle, RunTime)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Web_Socket_Config => {
				Some(NativeHost::Host::Info::GetWebSocketConfig::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Color_Scheme => {
				dev_log!("nativehost", "nativeHost:getOSColorScheme");

				Some(NativeHost::Host::Info::GetColorScheme::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Properties => {
				dev_log!("nativehost", "{}", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Properties);

				Some(NativeHost::Host::Info::OSProperties::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Statistics => {
				dev_log!("nativehost", "{}", Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Statistics);

				Some(NativeHost::Host::Info::OSStatistics::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_OS_Virtual_Machine_Hint => {
				dev_log!("nativehost", "nativeHost:getOSVirtualMachineHint");

				Some(Ok(json!(0)))
			},

			// ── Window state queries ────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Window_Always_On_Top => {
				dev_log!("window", "nativeHost:isWindowAlwaysOnTop");

				Some(NativeHost::Host::Info::HostProbe::Is_Always_On_Top::Fn())
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Full_Screen => {
				dev_log!("window", "{}", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Full_Screen);

				Some(NativeHost::Window::Geometry::IsFullscreen::Fn(ApplicationHandle).await)
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Maximized => {
				dev_log!("window", "{}", Store::Foundation::Vocabulary::IPC::Native_Host_Is_Maximized);

				Some(NativeHost::Window::Geometry::IsMaximized::Fn(ApplicationHandle).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Active_Window_ID => {
				dev_log!("window", "nativeHost:getActiveWindowId");

				Some(Ok(json!(1)))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Cursor_Screen_Point => {
				dev_log!("window", "nativeHost:getCursorScreenPoint");

				Some(Ok(CursorScreenPoint(&ApplicationHandle)))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Windows => Some(NativeHost::Window::Chrome::GetWindows::Fn(RunTime).await),

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Window_Count => {
				Some(NativeHost::Host::Info::HostProbe::Window_Count::Fn(&ApplicationHandle))
			},

			// ── Window extras ──────────────────────────────────────────────
			"nativeHost:hideWindow" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Hide_Window::Fn(&ApplicationHandle))
			},

			"nativeHost:showWindow" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Show_Window::Fn(&ApplicationHandle))
			},

			"nativeHost:setApplicationBadge" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Set_Application_Badge::Fn(&ApplicationHandle, &Arguments))
			},

			"nativeHost:getActiveWindowPosition" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Get_Active_Window_Position::Fn(&ApplicationHandle))
			},

			"nativeHost:getFreeDiskSpace" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Get_Free_Disk_Space::Fn(&Arguments))
			},

			"nativeHost:openWindow" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Open_Window::Fn(ApplicationHandle.clone()).await)
			},

			"nativeHost:isGPUCompositingEnabled" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Is_GPU_Compositing_Enabled::Fn())
			},

			"nativeHost:requestScreenCaptureAccess" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Request_Screen_Capture_Access::Fn())
			},

			"nativeHost:getNativeWindowHandle" => {
				Some(NativeHost::Window::Chrome::WindowExtras::Get_Native_Window_Handle::Fn())
			},

			// ── Host misc: toasts, zips, title double-click, probes ────────
			"nativeHost:showToast" => {
				Some(NativeHost::Host::Process::HostMisc::Notification::Show_Toast::Fn(&Arguments).await)
			},

			"nativeHost:clearToast" => {
				Some(NativeHost::Host::Process::HostMisc::Notification::Clear_Toast::Fn(&Arguments))
			},

			"nativeHost:clearToasts" => {
				Some(NativeHost::Host::Process::HostMisc::Notification::Clear_Toasts::Fn())
			},

			"nativeHost:createZipFile" => {
				Some(NativeHost::Host::Process::HostMisc::Zip::Create_Zip_File::Fn(&Arguments))
			},

			"nativeHost:cancelZipFile" => {
				Some(NativeHost::Host::Process::HostMisc::Zip::Cancel_Zip_File::Fn())
			},

			"nativeHost:handleTitleDoubleClick" => {
				Some(NativeHost::Host::Process::HostMisc::Window::Handle_Title_Double_Click::Fn(&ApplicationHandle))
			},

			"nativeHost:setWindowIgnoreMouseEvents" => {
				Some(NativeHost::Host::Process::HostMisc::Window::Set_Window_Ignore_Mouse_Events::Fn(&ApplicationHandle, &Arguments))
			},

			"nativeHost:getMediaAccessStatus" => {
				Some(NativeHost::Host::Process::HostMisc::Media::Get_Media_Access_Status::Fn(&Arguments))
			},

			"nativeHost:getAppWindows" => {
				Some(NativeHost::Host::Process::HostMisc::Media::Get_App_Windows::Fn(&Arguments))
			},

			"nativeHost:syncSystemWideKeybindings" => {
				Some(NativeHost::Host::Process::HostMisc::System::Sync_System_Wide_Keybindings::Fn(&Arguments))
			},

			"nativeHost:readProxyConfigWithPackage" => {
				Some(NativeHost::Host::Process::HostMisc::Proxy::Read_Proxy_Config_With_Package::Fn())
			},

			"nativeHost:resolveProxyWithPackage" => {
				Some(NativeHost::Host::Process::HostMisc::Proxy::Resolve_Proxy_With_Package::Fn(&Arguments))
			},

			"nativeHost:windowsGetStringRegKey" => {
				Some(NativeHost::Host::Process::HostMisc::Proxy::Windows_Get_String_Reg_Key::Fn(&Arguments))
			},

			"nativeHost:setWindowFolderLocation" => {
				Some(NativeHost::Host::Process::HostMisc::Window::Set_Window_Folder_Location::Fn(&Arguments))
			},

			"nativeHost:setWindowAssignmentContext" => {
				Some(NativeHost::Host::Process::HostMisc::Window::Set_Window_Assignment_Context::Fn(&Arguments))
			},

			"nativeHost:startTracing" | "nativeHost:stopTracing" => {
				Some(NativeHost::Host::Process::HostMisc::System::Tracing::Fn(command, &Arguments))
			},

			"nativeHost:profileRenderer" => {
				Some(NativeHost::Host::Process::HostMisc::System::Profile_Renderer::Fn(&Arguments))
			},

			// ── Clipboard image + screen capture ───────────────────────────
			"nativeHost:writeImage" => {
				Some(NativeHost::Clipboard::ClipboardWriteImage::Fn::Fn(Arguments).await)
			},

			"nativeHost:getScreenshot" => {
				Some(NativeHost::Shell::Capture::ScreenCapture::Get_Screenshot::Fn(&Arguments).await)
			},

			"nativeHost:captureAppWindow" => {
				Some(NativeHost::Shell::Capture::ScreenCapture::Capture_App_Window::Fn(&Arguments).await)
			},

			// ── Platform atoms with no Land equivalent: acknowledge ─────────
			"nativeHost:endAppWindowCaptureFeedback"
			| "nativeHost:startFileDrag"
			| "nativeHost:openGPUInfoWindow"
			| "nativeHost:openContentTracingWindow"
			| "nativeHost:setWindowOpacity"
			| "nativeHost:uploadFileViaMobileApi"
			| "nativeHost:writeElevated"
			| "nativeHost:showAgentsLauncher"
			| "nativeHost:claimAgentsWindowInvitation"
			| "nativeHost:releaseAgentsWindowInvitation"
			| "nativeHost:markAgentsWindowInvitationShown"
			| "nativeHost:getAgentHostEditorState"
			| "nativeHost:updateAgentHostEditorState" => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router"))),

			// ── Auxiliary window ───────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Open_Auxiliary_Window => {
				Some(NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn::Fn(ApplicationHandle.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Open_Dev_Tools_Window => {
				Some(NativeHost::Shell::Open::OpenDevTools::Fn(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Open_Agents_Window => {
				dev_log!(
					"window",

					"{} (acknowledged, no-op - window unsupported)",

					command
				);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router")))
			},

			// ── Window control (AppHandle-managed) ──────────────────────────
			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Focus_Window => {
				Some(NativeHost::Window::Chrome::FocusWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Maximize_Window => {
				Some(NativeHost::Window::Geometry::MaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Unmaximize_Window => {
				Some(NativeHost::Window::Geometry::UnmaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Minimize_Window => {
				Some(NativeHost::Window::Geometry::MinimizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Full_Screen => {
				Some(NativeHost::Window::Geometry::ToggleFullScreen::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State => {
				Some(NativeHost::Window::Chrome::OnDidChangeMaximizeState::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Close_Window => {
				Some(NativeHost::Window::Chrome::CloseWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top => {
				Some(NativeHost::Window::Chrome::SetWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top => {
				Some(NativeHost::Window::Chrome::ToggleWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Set_Represented_Filename => {
				Some(NativeHost::Window::Chrome::SetRepresentedFilename::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Set_Title => {
				Some(NativeHost::Window::Chrome::SetTitle::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Set_Document_Edited => {
				Some(NativeHost::Window::Chrome::SetDocumentEdited::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Set_Minimum_Size => {
				Some(NativeHost::Window::Geometry::SetMinimumSize::Fn(&ApplicationHandle, &Arguments))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Position_Window => {
				Some(NativeHost::Window::Geometry::PositionWindow::Fn(&ApplicationHandle, &Arguments))
			},

			// ── No-op lifecycle/cosmetic signals ────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Update_Window_Controls
			| Store::Foundation::Vocabulary::IPC::Native_Host_Notify_Ready
			| Store::Foundation::Vocabulary::IPC::Native_Host_Save_Window_Splash
			| Store::Foundation::Vocabulary::IPC::Native_Host_Update_Touch_Bar
			| Store::Foundation::Vocabulary::IPC::Native_Host_Move_Window_Top
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Background_Throttling
			| Store::Foundation::Vocabulary::IPC::Native_Host_Update_Window_Accent_Color => {
				dev_log!("window", "{}", command);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router")))
			},

			// ── OS operations ───────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Admin => {
				Some(NativeHost::Host::Info::HostProbe::Is_Admin::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Running_Under_ARM64_Translation => {
				Some(NativeHost::Host::Info::IsRunningUnderARM64Translation::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Has_WSL_Feature_Installed => {
				Some(NativeHost::Host::Info::HasWSLFeatureInstalled::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Show_Item_In_Folder => {
				Some(NativeHost::Shell::Open::ShowItemInFolder::Fn(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Open_External => {
				Some(NativeHost::Shell::Open::OpenExternal::Dispatch::Fn::Fn(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Move_Item_To_Trash => {
				dev_log!("nativehost", "nativeHost:moveItemToTrash");

				Some(NativeHost::Shell::Open::MoveItemToTrash::Fn(Arguments).await)
			},

			// ── Clipboard ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Text => {
				dev_log!("clipboard", "readClipboardText");

				Some(NativeHost::Clipboard::ClipboardReadText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Text => {
				dev_log!("clipboard", "writeClipboardText");

				Some(NativeHost::Clipboard::ClipboardWriteText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Find_Text => {
				dev_log!("clipboard", "readClipboardFindText");

				Some(NativeHost::Clipboard::ClipboardReadFindText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Find_Text => {
				dev_log!("clipboard", "writeClipboardFindText");

				Some(NativeHost::Clipboard::ClipboardWriteFindText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Read_Clipboard_Buffer => {
				dev_log!("clipboard", "readClipboardBuffer");

				Some(NativeHost::Clipboard::ClipboardReadBuffer::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Write_Clipboard_Buffer => {
				dev_log!("clipboard", "writeClipboardBuffer");

				Some(NativeHost::Clipboard::ClipboardWriteBuffer::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Has_Clipboard => {
				dev_log!("clipboard", "hasClipboard");

				Some(NativeHost::Clipboard::ClipboardHas::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Read_Image => {
				dev_log!("clipboard", "readImage");

				Some(NativeHost::Clipboard::ClipboardReadImage::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Trigger_Paste => {
				dev_log!("clipboard", "triggerPaste");

				Some(NativeHost::Clipboard::ClipboardTriggerPaste::Fn(Arguments).await)
			},

			// ── Process / Network ───────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Process_ID => Some(Ok(json!(std::process::id()))),

			Store::Foundation::Vocabulary::IPC::Native_Host_Kill_Process => {
				Some(NativeHost::Host::Process::KillProcess::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Find_Free_Port => {
				Some(NativeHost::Shell::Port::FindFreePort::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Port_Free => {
				Some(NativeHost::Shell::Port::IsPortFree::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Resolve_Proxy => {
				Some(NativeHost::Host::Info::ResolveProxy::Fn(Arguments))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Lookup_Authorization => {
				Some(Ok(json!({"username":"","password":""})))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Lookup_Kerberos_Authorization => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router"))),

			Store::Foundation::Vocabulary::IPC::Native_Host_Load_Certificates => Some(Ok(json!([]))),

			// ── Lifecycle ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Relaunch => {
				Some(NativeHost::Host::Process::Relaunch::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Reload => {
				Some(NativeHost::Host::Process::Reload::Fn::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Quit => {
				Some(NativeHost::Host::Process::Quit::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Exit => {
				Some(NativeHost::Host::Process::Exit::Fn(ApplicationHandle, Arguments).await)
			},

			// ── Dev tools ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Open_Dev_Tools => {
				Some(
					NativeHost::Shell::Open::OpenDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Dev_Tools => {
				Some(
					NativeHost::Shell::Open::ToggleDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Power ───────────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Get_System_Idle_State => {
				Some(NativeHost::Host::Info::GetSystemIdleState::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_System_Idle_Time => {
				Some(NativeHost::Host::Info::GetSystemIdleTime::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Get_Current_Thermal_State => {
				Some(NativeHost::Host::Info::HostProbe::Thermal_State::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Is_On_Battery_Power => {
				Some(NativeHost::Power::PowerSaveBlocker::On_Battery::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Start_Power_Save_Blocker => {
				Some(NativeHost::Power::PowerSaveBlocker::Start::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Stop_Power_Save_Blocker => {
				Some(NativeHost::Power::PowerSaveBlocker::Stop::Fn(&Arguments))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Is_Power_Save_Blocker_Started => {
				Some(NativeHost::Power::PowerSaveBlocker::Is_Started::Fn())
			},

			// ── macOS tab commands ─────────────────────────────────────────
			// Land has one window per tab: "new tab" and "move tab to new
			// window" both open a workbench window.
			Store::Foundation::Vocabulary::IPC::Native_Host_New_Window_Tab
			| Store::Foundation::Vocabulary::IPC::Native_Host_Move_Window_Tab_To_New_Window => {
				Some(NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn::Fn(ApplicationHandle.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Show_Previous_Window_Tab
			| Store::Foundation::Vocabulary::IPC::Native_Host_Show_Next_Window_Tab
			| Store::Foundation::Vocabulary::IPC::Native_Host_Merge_All_Window_Tabs
			| Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Window_Tabs_Bar => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router"))),

			// ── Shell command install ───────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host_Install_Shell_Command => {
				Some(NativeHost::Shell::Install::InstallShellCommand::Dispatch::Fn::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host_Uninstall_Shell_Command => {
				Some(NativeHost::Shell::Install::UninstallShellCommand::Fn::Fn(Arguments).await)
			},

			// ── Window capability compiled out ──────────────────────────────
			#[Rail::unless("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host_Focus_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Close_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Maximize_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Unmaximize_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Minimize_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Full_Screen
			| Store::Foundation::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top
			| Store::Foundation::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Represented_Filename
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Title
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Document_Edited
			| Store::Foundation::Vocabulary::IPC::Native_Host_Set_Minimum_Size
			| Store::Foundation::Vocabulary::IPC::Native_Host_Position_Window
			| Store::Foundation::Vocabulary::IPC::Native_Host_Is_Full_Screen
			| Store::Foundation::Vocabulary::IPC::Native_Host_Is_Maximized
			| Store::Foundation::Vocabulary::IPC::Native_Host_Get_Windows => {
				Some(Err(String::from(
					"capability `Window` is not compiled in this build",
				)))
			},
		},

			// ── Not a nativeHost command this router handles ────────────────
		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Native::NativeHost,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

/// Returns the desktop cursor position in DIP screen coordinates.
///
/// On Windows the physical `GetCursorPos` point is divided by the `main`
/// window's scale factor (1.0 when no window or scale factor is available).
/// Other hosts keep the historical `{ x: 0, y: 0 }` answer.
#[cfg(target_os = "windows")]
fn CursorScreenPoint(ApplicationHandle: &tauri::AppHandle) -> Value {
	#[repr(C)]
	struct Point {
		x: i32,

		y: i32,
	}

	#[link(name = "user32")]
	unsafe extern "system" {
		fn GetCursorPos(lpPoint: *mut Point) -> i32;
	}

	let mut Cursor = Point { x: 0, y: 0 };

	if unsafe { GetCursorPos(&mut Cursor) } == 0 {
		return json!({ "x": 0, "y": 0 });
	}

	let Scale = {
		use tauri::Manager;

		ApplicationHandle
			.get_webview_window("main")
			.and_then(|Window| Window.scale_factor().ok())
			.filter(|Factor| Factor.is_finite() && *Factor > 0.0)
			.unwrap_or(1.0)
	};

	json!({
		"x": (Cursor.x as f64 / Scale).round() as i64,
		"y": (Cursor.y as f64 / Scale).round() as i64,
	})
}

#[cfg(not(target_os = "windows"))]
fn CursorScreenPoint(_ApplicationHandle: &tauri::AppHandle) -> Value {
	json!({ "x": 0, "y": 0 })
}
