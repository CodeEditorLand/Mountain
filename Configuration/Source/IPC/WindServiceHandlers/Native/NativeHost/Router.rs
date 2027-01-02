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
			Store::Foundation::Vocabulary::IPC::Native_Host::Pick_Folder_And_Open::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Pick_File_And_Open::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Pick_File_Folder_And_Open::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Pick_Workspace_And_Open::Const => {
				Some(NativeHost::Shell::Dialog::PickFolder::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Show_Open_Dialog::Const => {
				Some(
					NativeHost::Shell::Dialog::ShowOpenDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Show_Save_Dialog::Const => {
				Some(
					NativeHost::Shell::Dialog::ShowSaveDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Show_Message_Box::Const => {
				Some(
					NativeHost::Shell::Dialog::ShowMessageBox::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Environment / OS info ───────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Environment_Paths::Const => {
				Some(
					NativeHost::Host::Info::GetEnvironmentPaths::Fn(ApplicationHandle, RunTime)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Web_Socket_Config::Const => {
				Some(NativeHost::Host::Info::GetWebSocketConfig::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Color_Scheme::Const => {
				dev_log!("nativehost", "nativeHost:getOSColorScheme");

				Some(NativeHost::Host::Info::GetColorScheme::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Properties::Const => {
				dev_log!("nativehost", "{}", Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Properties::Const);

				Some(NativeHost::Host::Info::OSProperties::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Statistics::Const => {
				dev_log!("nativehost", "{}", Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Statistics::Const);

				Some(NativeHost::Host::Info::OSStatistics::Fn::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Virtual_Machine_Hint::Const => {
				dev_log!("nativehost", "nativeHost:getOSVirtualMachineHint");

				Some(Ok(json!(0)))
			},

			// ── Window state queries ────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Window_Always_On_Top::Const => {
				dev_log!("window", "nativeHost:isWindowAlwaysOnTop");

				Some(NativeHost::Host::Info::HostProbe::Is_Always_On_Top::Fn())
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Full_Screen::Const => {
				dev_log!("window", "{}", Store::Foundation::Vocabulary::IPC::Native_Host::Is_Full_Screen::Const);

				Some(NativeHost::Window::Geometry::IsFullscreen::Fn(ApplicationHandle).await)
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Maximized::Const => {
				dev_log!("window", "{}", Store::Foundation::Vocabulary::IPC::Native_Host::Is_Maximized::Const);

				Some(NativeHost::Window::Geometry::IsMaximized::Fn(ApplicationHandle).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Active_Window_ID::Const => {
				dev_log!("window", "nativeHost:getActiveWindowId");

				Some(Ok(json!(1)))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Cursor_Screen_Point::Const => {
				dev_log!("window", "nativeHost:getCursorScreenPoint");

				Some(Ok(CursorScreenPoint(&ApplicationHandle)))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Windows::Const => Some(NativeHost::Window::Chrome::GetWindows::Fn(RunTime).await),

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Window_Count::Const => {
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
			Store::Foundation::Vocabulary::IPC::Native_Host::Open_Auxiliary_Window::Const => {
				Some(NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn::Fn(ApplicationHandle.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Open_Dev_Tools_Window::Const => {
				Some(NativeHost::Shell::Open::OpenDevTools::Fn(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Open_Agents_Window::Const => {
				dev_log!(
					"window",

					"{} (acknowledged, no-op - window unsupported)",

					command
				);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router")))
			},

			// ── Window control (AppHandle-managed) ──────────────────────────
			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Focus_Window::Const => {
				Some(NativeHost::Window::Chrome::FocusWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Maximize_Window::Const => {
				Some(NativeHost::Window::Geometry::MaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Unmaximize_Window::Const => {
				Some(NativeHost::Window::Geometry::UnmaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Minimize_Window::Const => {
				Some(NativeHost::Window::Geometry::MinimizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Full_Screen::Const => {
				Some(NativeHost::Window::Geometry::ToggleFullScreen::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::On_Did_Change_Maximize_State::Const => {
				Some(NativeHost::Window::Chrome::OnDidChangeMaximizeState::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Close_Window::Const => {
				Some(NativeHost::Window::Chrome::CloseWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Set_Window_Always_On_Top::Const => {
				Some(NativeHost::Window::Chrome::SetWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Window_Always_On_Top::Const => {
				Some(NativeHost::Window::Chrome::ToggleWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Set_Represented_Filename::Const => {
				Some(NativeHost::Window::Chrome::SetRepresentedFilename::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Set_Title::Const => {
				Some(NativeHost::Window::Chrome::SetTitle::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Set_Document_Edited::Const => {
				Some(NativeHost::Window::Chrome::SetDocumentEdited::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Set_Minimum_Size::Const => {
				Some(NativeHost::Window::Geometry::SetMinimumSize::Fn(&ApplicationHandle, &Arguments))
			},

			#[Rail::when("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Position_Window::Const => {
				Some(NativeHost::Window::Geometry::PositionWindow::Fn(&ApplicationHandle, &Arguments))
			},

			// ── No-op lifecycle/cosmetic signals ────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Update_Window_Controls::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Notify_Ready::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Save_Window_Splash::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Update_Touch_Bar::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Move_Window_Top::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Background_Throttling::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Update_Window_Accent_Color::Const => {
				dev_log!("window", "{}", command);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router")))
			},

			// ── OS operations ───────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Admin::Const => {
				Some(NativeHost::Host::Info::HostProbe::Is_Admin::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Running_Under_ARM64_Translation::Const => {
				Some(NativeHost::Host::Info::IsRunningUnderARM64Translation::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Has_WSL_Feature_Installed::Const => {
				Some(NativeHost::Host::Info::HasWSLFeatureInstalled::Fn().await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Show_Item_In_Folder::Const => {
				Some(NativeHost::Shell::Open::ShowItemInFolder::Fn(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Open_External::Const => {
				Some(NativeHost::Shell::Open::OpenExternal::Dispatch::Fn::Fn(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Move_Item_To_Trash::Const => {
				dev_log!("nativehost", "nativeHost:moveItemToTrash");

				Some(NativeHost::Shell::Open::MoveItemToTrash::Fn(Arguments).await)
			},

			// ── Clipboard ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Read_Clipboard_Text::Const => {
				dev_log!("clipboard", "readClipboardText");

				Some(NativeHost::Clipboard::ClipboardReadText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Write_Clipboard_Text::Const => {
				dev_log!("clipboard", "writeClipboardText");

				Some(NativeHost::Clipboard::ClipboardWriteText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Read_Clipboard_Find_Text::Const => {
				dev_log!("clipboard", "readClipboardFindText");

				Some(NativeHost::Clipboard::ClipboardReadFindText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Write_Clipboard_Find_Text::Const => {
				dev_log!("clipboard", "writeClipboardFindText");

				Some(NativeHost::Clipboard::ClipboardWriteFindText::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Read_Clipboard_Buffer::Const => {
				dev_log!("clipboard", "readClipboardBuffer");

				Some(NativeHost::Clipboard::ClipboardReadBuffer::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Write_Clipboard_Buffer::Const => {
				dev_log!("clipboard", "writeClipboardBuffer");

				Some(NativeHost::Clipboard::ClipboardWriteBuffer::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Has_Clipboard::Const => {
				dev_log!("clipboard", "hasClipboard");

				Some(NativeHost::Clipboard::ClipboardHas::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Read_Image::Const => {
				dev_log!("clipboard", "readImage");

				Some(NativeHost::Clipboard::ClipboardReadImage::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Trigger_Paste::Const => {
				dev_log!("clipboard", "triggerPaste");

				Some(NativeHost::Clipboard::ClipboardTriggerPaste::Fn(Arguments).await)
			},

			// ── Process / Network ───────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Process_ID::Const => Some(Ok(json!(std::process::id()))),

			Store::Foundation::Vocabulary::IPC::Native_Host::Kill_Process::Const => {
				Some(NativeHost::Host::Process::KillProcess::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Find_Free_Port::Const => {
				Some(NativeHost::Shell::Port::FindFreePort::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Port_Free::Const => {
				Some(NativeHost::Shell::Port::IsPortFree::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Resolve_Proxy::Const => {
				Some(NativeHost::Host::Info::ResolveProxy::Fn(Arguments))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Lookup_Authorization::Const => {
				Some(Ok(json!({"username":"","password":""})))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Lookup_Kerberos_Authorization::Const => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router"))),

			Store::Foundation::Vocabulary::IPC::Native_Host::Load_Certificates::Const => Some(Ok(json!([]))),

			// ── Lifecycle ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Relaunch::Const => {
				Some(NativeHost::Host::Process::Relaunch::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Reload::Const => {
				Some(NativeHost::Host::Process::Reload::Fn::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Quit::Const => {
				Some(NativeHost::Host::Process::Quit::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Exit::Const => {
				Some(NativeHost::Host::Process::Exit::Fn(ApplicationHandle, Arguments).await)
			},

			// ── Dev tools ───────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Open_Dev_Tools::Const => {
				Some(
					NativeHost::Shell::Open::OpenDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Dev_Tools::Const => {
				Some(
					NativeHost::Shell::Open::ToggleDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Power ───────────────────────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Get_System_Idle_State::Const => {
				Some(NativeHost::Host::Info::GetSystemIdleState::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_System_Idle_Time::Const => {
				Some(NativeHost::Host::Info::GetSystemIdleTime::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Get_Current_Thermal_State::Const => {
				Some(NativeHost::Host::Info::HostProbe::Thermal_State::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Is_On_Battery_Power::Const => {
				Some(NativeHost::Power::PowerSaveBlocker::On_Battery::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Start_Power_Save_Blocker::Const => {
				Some(NativeHost::Power::PowerSaveBlocker::Start::Fn())
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Stop_Power_Save_Blocker::Const => {
				Some(NativeHost::Power::PowerSaveBlocker::Stop::Fn(&Arguments))
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Is_Power_Save_Blocker_Started::Const => {
				Some(NativeHost::Power::PowerSaveBlocker::Is_Started::Fn())
			},

			// ── macOS tab commands ─────────────────────────────────────────
			// Land has one window per tab: "new tab" and "move tab to new
			// window" both open a workbench window.
			Store::Foundation::Vocabulary::IPC::Native_Host::New_Window_Tab::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Move_Window_Tab_To_New_Window::Const => {
				Some(NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn::Fn(ApplicationHandle.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Show_Previous_Window_Tab::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Show_Next_Window_Tab::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Merge_All_Window_Tabs::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Window_Tabs_Bar::Const => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("NativeHost:Router"))),

			// ── Shell command install ───────────────────────────────────────
			Store::Foundation::Vocabulary::IPC::Native_Host::Install_Shell_Command::Const => {
				Some(NativeHost::Shell::Install::InstallShellCommand::Dispatch::Fn::Fn(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Native_Host::Uninstall_Shell_Command::Const => {
				Some(NativeHost::Shell::Install::UninstallShellCommand::Fn::Fn(Arguments).await)
			},

			// ── Window capability compiled out ──────────────────────────────
			#[Rail::unless("Capability/Window")]
			Store::Foundation::Vocabulary::IPC::Native_Host::Focus_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Close_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Maximize_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Unmaximize_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Minimize_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Full_Screen::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::On_Did_Change_Maximize_State::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Window_Always_On_Top::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Window_Always_On_Top::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Represented_Filename::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Title::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Document_Edited::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Set_Minimum_Size::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Position_Window::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Is_Full_Screen::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Is_Maximized::Const
			| Store::Foundation::Vocabulary::IPC::Native_Host::Get_Windows::Const => {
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
