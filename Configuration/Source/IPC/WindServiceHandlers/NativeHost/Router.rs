//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::Router: routes nativeHost commands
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
//!   `NativeHost::HostMisc`, which answers real platform data where available
//!   and refuses unsupported backends explicitly.
//! - Refuses an unknown command with `None` (mechanism: `Fallback: None`).
//!
//! ## Limits
//!
//! - Does not log every command; only arms with an explicit `dev_log!` do.
//! - Rows gated by `#[Rail::when("Capability/Window")]` are compiled only when
//!   that capability is on.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::NativeHost,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes nativeHost commands. Returns `Some(result)` for handled commands,
/// `None` otherwise.
#[Rail::gated]
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// ── Dialogs ─────────────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Pick_Folder_And_Open
			| Store::Vocabulary::IPC::Native_Host_Pick_File_And_Open
			| Store::Vocabulary::IPC::Native_Host_Pick_File_Folder_And_Open
			| Store::Vocabulary::IPC::Native_Host_Pick_Workspace_And_Open => {
				Some(NativeHost::PickFolder::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Show_Open_Dialog => {
				Some(
					NativeHost::ShowOpenDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Vocabulary::IPC::Native_Host_Show_Save_Dialog => {
				Some(
					NativeHost::ShowSaveDialog::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Vocabulary::IPC::Native_Host_Show_Message_Box => {
				Some(
					NativeHost::ShowMessageBox::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Environment / OS info ───────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Get_Environment_Paths => {
				Some(
					NativeHost::GetEnvironmentPaths::Fn(ApplicationHandle, RunTime)
						.await,
				)
			},

			Store::Vocabulary::IPC::Native_Host_Get_Web_Socket_Config => {
				Some(NativeHost::GetWebSocketConfig::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Get_OS_Color_Scheme => {
				dev_log!("nativehost", "nativeHost:getOSColorScheme");

				Some(NativeHost::GetColorScheme::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Get_OS_Properties => {
				dev_log!("nativehost", "{}", Store::Vocabulary::IPC::Native_Host_Get_OS_Properties);

				Some(NativeHost::OSProperties::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Get_OS_Statistics => {
				dev_log!("nativehost", "{}", Store::Vocabulary::IPC::Native_Host_Get_OS_Statistics);

				Some(NativeHost::OSStatistics::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Get_OS_Virtual_Machine_Hint => {
				dev_log!("nativehost", "nativeHost:getOSVirtualMachineHint");

				Some(Ok(json!(0)))
			},

			// ── Window state queries ────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Is_Window_Always_On_Top => {
				dev_log!("window", "nativeHost:isWindowAlwaysOnTop");

				Some(NativeHost::HostProbe::Is_Always_On_Top())
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Is_Full_Screen => {
				dev_log!("window", "{}", Store::Vocabulary::IPC::Native_Host_Is_Full_Screen);

				Some(NativeHost::IsFullscreen::Fn(ApplicationHandle).await)
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Is_Maximized => {
				dev_log!("window", "{}", Store::Vocabulary::IPC::Native_Host_Is_Maximized);

				Some(NativeHost::IsMaximized::Fn(ApplicationHandle).await)
			},

			Store::Vocabulary::IPC::Native_Host_Get_Active_Window_Id => {
				dev_log!("window", "nativeHost:getActiveWindowId");

				Some(Ok(json!(1)))
			},

			Store::Vocabulary::IPC::Native_Host_Get_Cursor_Screen_Point => {
				dev_log!("window", "nativeHost:getCursorScreenPoint");

				Some(Ok(json!({ "x": 0, "y": 0 })))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Get_Windows => Some(NativeHost::GetWindows::Fn(RunTime).await),

			Store::Vocabulary::IPC::Native_Host_Get_Window_Count => {
				Some(NativeHost::HostProbe::Window_Count(&ApplicationHandle))
			},

			// ── Window extras ──────────────────────────────────────────────
			"nativeHost:hideWindow" => {
				Some(NativeHost::WindowExtras::Hide_Window(&ApplicationHandle))
			},

			"nativeHost:showWindow" => {
				Some(NativeHost::WindowExtras::Show_Window(&ApplicationHandle))
			},

			"nativeHost:setApplicationBadge" => {
				Some(NativeHost::WindowExtras::Set_Application_Badge(&ApplicationHandle, &Arguments))
			},

			"nativeHost:getActiveWindowPosition" => {
				Some(NativeHost::WindowExtras::Get_Active_Window_Position(&ApplicationHandle))
			},

			"nativeHost:getFreeDiskSpace" => {
				Some(NativeHost::WindowExtras::Get_Free_Disk_Space(&Arguments))
			},

			"nativeHost:openWindow" => {
				Some(NativeHost::WindowExtras::Open_Window(ApplicationHandle.clone()).await)
			},

			"nativeHost:isGPUCompositingEnabled" => {
				Some(NativeHost::WindowExtras::Is_GPU_Compositing_Enabled())
			},

			"nativeHost:requestScreenCaptureAccess" => {
				Some(NativeHost::WindowExtras::Request_Screen_Capture_Access())
			},

			"nativeHost:getNativeWindowHandle" => {
				Some(NativeHost::WindowExtras::Get_Native_Window_Handle())
			},

			// ── Host misc: toasts, zips, title double-click, probes ────────
			"nativeHost:showToast" => {
				Some(NativeHost::HostMisc::Show_Toast(&Arguments).await)
			},

			"nativeHost:clearToast" => {
				Some(NativeHost::HostMisc::Clear_Toast(&Arguments))
			},

			"nativeHost:clearToasts" => {
				Some(NativeHost::HostMisc::Clear_Toasts())
			},

			"nativeHost:createZipFile" => {
				Some(NativeHost::HostMisc::Create_Zip_File(&Arguments))
			},

			"nativeHost:cancelZipFile" => {
				Some(NativeHost::HostMisc::Cancel_Zip_File())
			},

			"nativeHost:handleTitleDoubleClick" => {
				Some(NativeHost::HostMisc::Handle_Title_Double_Click(&ApplicationHandle))
			},

			"nativeHost:setWindowIgnoreMouseEvents" => {
				Some(NativeHost::HostMisc::Set_Window_Ignore_Mouse_Events(&ApplicationHandle, &Arguments))
			},

			"nativeHost:getMediaAccessStatus" => {
				Some(NativeHost::HostMisc::Get_Media_Access_Status(&Arguments))
			},

			"nativeHost:getAppWindows" => {
				Some(NativeHost::HostMisc::Get_App_Windows(&Arguments))
			},

			"nativeHost:syncSystemWideKeybindings" => {
				Some(NativeHost::HostMisc::Sync_System_Wide_Keybindings(&Arguments))
			},

			"nativeHost:readProxyConfigWithPackage" => {
				Some(NativeHost::HostMisc::Read_Proxy_Config_With_Package())
			},

			"nativeHost:resolveProxyWithPackage" => {
				Some(NativeHost::HostMisc::Resolve_Proxy_With_Package(&Arguments))
			},

			"nativeHost:windowsGetStringRegKey" => {
				Some(NativeHost::HostMisc::Windows_Get_String_Reg_Key(&Arguments))
			},

			"nativeHost:setWindowFolderLocation" => {
				Some(NativeHost::HostMisc::Set_Window_Folder_Location(&Arguments))
			},

			"nativeHost:setWindowAssignmentContext" => {
				Some(NativeHost::HostMisc::Set_Window_Assignment_Context(&Arguments))
			},

			"nativeHost:startTracing" | "nativeHost:stopTracing" => {
				Some(NativeHost::HostMisc::Tracing(command, &Arguments))
			},

			"nativeHost:profileRenderer" => {
				Some(NativeHost::HostMisc::Profile_Renderer(&Arguments))
			},

			// ── Clipboard image + screen capture ───────────────────────────
			"nativeHost:writeImage" => {
				Some(NativeHost::ClipboardWriteImage::Fn(Arguments).await)
			},

			"nativeHost:getScreenshot" => {
				Some(NativeHost::ScreenCapture::Get_Screenshot(&Arguments).await)
			},

			"nativeHost:captureAppWindow" => {
				Some(NativeHost::ScreenCapture::Capture_App_Window(&Arguments).await)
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
			| "nativeHost:updateAgentHostEditorState" => Some(Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Router"))),

			// ── Auxiliary window ───────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Open_Auxiliary_Window => {
				Some(NativeHost::OpenAuxiliaryWindow::Fn(ApplicationHandle.clone()).await)
			},

			Store::Vocabulary::IPC::Native_Host_Open_Dev_Tools_Window => {
				Some(NativeHost::OpenDevTools::Fn(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Open_Agents_Window => {
				dev_log!(
					"window",

					"{} (acknowledged, no-op - window unsupported)",

					command
				);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Router")))
			},

			// ── Window control (AppHandle-managed) ──────────────────────────
			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Focus_Window => {
				Some(NativeHost::FocusWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Maximize_Window => {
				Some(NativeHost::MaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Unmaximize_Window => {
				Some(NativeHost::UnmaximizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Minimize_Window => {
				Some(NativeHost::MinimizeWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Toggle_Full_Screen => {
				Some(NativeHost::ToggleFullScreen::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State => {
				Some(NativeHost::OnDidChangeMaximizeState::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Close_Window => {
				Some(NativeHost::CloseWindow::Fn(&ApplicationHandle, command))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top => {
				Some(NativeHost::SetWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top => {
				Some(NativeHost::ToggleWindowAlwaysOnTop::Fn(
					&ApplicationHandle,

					command,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Set_Represented_Filename => {
				Some(NativeHost::SetRepresentedFilename::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Set_Title => {
				Some(NativeHost::SetTitle::Fn(
					&ApplicationHandle,

					command,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Set_Document_Edited => {
				Some(NativeHost::SetDocumentEdited::Fn(
					&ApplicationHandle,

					&Arguments,
				))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Set_Minimum_Size => {
				Some(NativeHost::SetMinimumSize::Fn(&ApplicationHandle, &Arguments))
			},

			#[Rail::when("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Position_Window => {
				Some(NativeHost::PositionWindow::Fn(&ApplicationHandle, &Arguments))
			},

			// ── No-op lifecycle/cosmetic signals ────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Update_Window_Controls
			| Store::Vocabulary::IPC::Native_Host_Notify_Ready
			| Store::Vocabulary::IPC::Native_Host_Save_Window_Splash
			| Store::Vocabulary::IPC::Native_Host_Update_Touch_Bar
			| Store::Vocabulary::IPC::Native_Host_Move_Window_Top
			| Store::Vocabulary::IPC::Native_Host_Set_Background_Throttling
			| Store::Vocabulary::IPC::Native_Host_Update_Window_Accent_Color => {
				dev_log!("window", "{}", command);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Router")))
			},

			// ── OS operations ───────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Is_Admin => {
				Some(NativeHost::HostProbe::Is_Admin())
			},

			Store::Vocabulary::IPC::Native_Host_Is_Running_Under_ARM64_Translation => {
				Some(NativeHost::IsRunningUnderARM64Translation::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Has_WSL_Feature_Installed => {
				Some(NativeHost::HasWSLFeatureInstalled::Fn().await)
			},

			Store::Vocabulary::IPC::Native_Host_Show_Item_In_Folder => {
				Some(NativeHost::ShowItemInFolder::Fn(RunTime, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Open_External => {
				Some(NativeHost::OpenExternal::Fn(RunTime, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Move_Item_To_Trash => {
				dev_log!("nativehost", "nativeHost:moveItemToTrash");

				Some(NativeHost::MoveItemToTrash::Fn(Arguments).await)
			},

			// ── Clipboard ───────────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Text => {
				dev_log!("clipboard", "readClipboardText");

				Some(NativeHost::ClipboardReadText::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Text => {
				dev_log!("clipboard", "writeClipboardText");

				Some(NativeHost::ClipboardWriteText::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Find_Text => {
				dev_log!("clipboard", "readClipboardFindText");

				Some(NativeHost::ClipboardReadFindText::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Find_Text => {
				dev_log!("clipboard", "writeClipboardFindText");

				Some(NativeHost::ClipboardWriteFindText::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Read_Clipboard_Buffer => {
				dev_log!("clipboard", "readClipboardBuffer");

				Some(NativeHost::ClipboardReadBuffer::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Write_Clipboard_Buffer => {
				dev_log!("clipboard", "writeClipboardBuffer");

				Some(NativeHost::ClipboardWriteBuffer::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Has_Clipboard => {
				dev_log!("clipboard", "hasClipboard");

				Some(NativeHost::ClipboardHas::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Read_Image => {
				dev_log!("clipboard", "readImage");

				Some(NativeHost::ClipboardReadImage::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Trigger_Paste => {
				dev_log!("clipboard", "triggerPaste");

				Some(NativeHost::ClipboardTriggerPaste::Fn(Arguments).await)
			},

			// ── Process / Network ───────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Get_Process_Id => Some(Ok(json!(std::process::id()))),

			Store::Vocabulary::IPC::Native_Host_Kill_Process => {
				Some(NativeHost::KillProcess::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Find_Free_Port => {
				Some(NativeHost::FindFreePort::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Is_Port_Free => {
				Some(NativeHost::IsPortFree::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Resolve_Proxy => {
				Some(NativeHost::ResolveProxy::Fn(Arguments))
			},

			Store::Vocabulary::IPC::Native_Host_Lookup_Authorization => {
				Some(Ok(json!({"username":"","password":""})))
			},

			Store::Vocabulary::IPC::Native_Host_Lookup_Kerberos_Authorization => Some(Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Router"))),

			Store::Vocabulary::IPC::Native_Host_Load_Certificates => Some(Ok(json!([]))),

			// ── Lifecycle ───────────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Relaunch => {
				Some(NativeHost::Relaunch::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Reload => {
				Some(NativeHost::Reload::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Quit => {
				Some(NativeHost::Quit::Fn(ApplicationHandle, Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Exit => {
				Some(NativeHost::Exit::Fn(ApplicationHandle, Arguments).await)
			},

			// ── Dev tools ───────────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Open_Dev_Tools => {
				Some(
					NativeHost::OpenDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			Store::Vocabulary::IPC::Native_Host_Toggle_Dev_Tools => {
				Some(
					NativeHost::ToggleDevTools::Fn(ApplicationHandle, Arguments)
						.await,
				)
			},

			// ── Power ───────────────────────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Get_System_Idle_State => {
				Some(NativeHost::GetSystemIdleState::Fn())
			},

			Store::Vocabulary::IPC::Native_Host_Get_System_Idle_Time => {
				Some(NativeHost::GetSystemIdleTime::Fn())
			},

			Store::Vocabulary::IPC::Native_Host_Get_Current_Thermal_State => {
				Some(NativeHost::HostProbe::Thermal_State())
			},

			Store::Vocabulary::IPC::Native_Host_Is_On_Battery_Power => {
				Some(NativeHost::PowerSaveBlocker::On_Battery())
			},

			Store::Vocabulary::IPC::Native_Host_Start_Power_Save_Blocker => {
				Some(NativeHost::PowerSaveBlocker::Start())
			},

			Store::Vocabulary::IPC::Native_Host_Stop_Power_Save_Blocker => {
				Some(NativeHost::PowerSaveBlocker::Stop(&Arguments))
			},

			Store::Vocabulary::IPC::Native_Host_Is_Power_Save_Blocker_Started => {
				Some(NativeHost::PowerSaveBlocker::Is_Started())
			},

			// ── macOS tab commands ─────────────────────────────────────────
			// Land has one window per tab: "new tab" and "move tab to new
			// window" both open a workbench window.
			Store::Vocabulary::IPC::Native_Host_New_Window_Tab
			| Store::Vocabulary::IPC::Native_Host_Move_Window_Tab_To_New_Window => {
				Some(NativeHost::OpenAuxiliaryWindow::Fn(ApplicationHandle.clone()).await)
			},

			Store::Vocabulary::IPC::Native_Host_Show_Previous_Window_Tab
			| Store::Vocabulary::IPC::Native_Host_Show_Next_Window_Tab
			| Store::Vocabulary::IPC::Native_Host_Merge_All_Window_Tabs
			| Store::Vocabulary::IPC::Native_Host_Toggle_Window_Tabs_Bar => Some(Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:Router"))),

			// ── Shell command install ───────────────────────────────────────
			Store::Vocabulary::IPC::Native_Host_Install_Shell_Command => {
				Some(NativeHost::InstallShellCommand::Fn(Arguments).await)
			},

			Store::Vocabulary::IPC::Native_Host_Uninstall_Shell_Command => {
				Some(NativeHost::UninstallShellCommand::Fn(Arguments).await)
			},

			// ── Window capability compiled out ──────────────────────────────
			#[Rail::unless("Capability/Window")]
			Store::Vocabulary::IPC::Native_Host_Focus_Window
			| Store::Vocabulary::IPC::Native_Host_Close_Window
			| Store::Vocabulary::IPC::Native_Host_Maximize_Window
			| Store::Vocabulary::IPC::Native_Host_Unmaximize_Window
			| Store::Vocabulary::IPC::Native_Host_Minimize_Window
			| Store::Vocabulary::IPC::Native_Host_Toggle_Full_Screen
			| Store::Vocabulary::IPC::Native_Host_On_Did_Change_Maximize_State
			| Store::Vocabulary::IPC::Native_Host_Set_Window_Always_On_Top
			| Store::Vocabulary::IPC::Native_Host_Toggle_Window_Always_On_Top
			| Store::Vocabulary::IPC::Native_Host_Set_Represented_Filename
			| Store::Vocabulary::IPC::Native_Host_Set_Title
			| Store::Vocabulary::IPC::Native_Host_Set_Document_Edited
			| Store::Vocabulary::IPC::Native_Host_Set_Minimum_Size
			| Store::Vocabulary::IPC::Native_Host_Position_Window
			| Store::Vocabulary::IPC::Native_Host_Is_Full_Screen
			| Store::Vocabulary::IPC::Native_Host_Is_Maximized
			| Store::Vocabulary::IPC::Native_Host_Get_Windows => {
				Some(Err(String::from(
					"capability `Window` is not compiled in this build",
				)))
			},
		},

			// ── Not a nativeHost command this router handles ────────────────
		Fallback: None,
	}
}
