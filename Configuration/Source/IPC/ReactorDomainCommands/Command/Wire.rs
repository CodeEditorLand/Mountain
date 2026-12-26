//! # LibraryMountain::IPC::ReactorDomainCommands::Command::Wire: command to wire constant

impl super::Enum {
	/// The `Store::Foundation::Vocabulary::IPC` wire constant for this command.
	pub fn wire(&self) -> &'static str {
		match self {
			Self::CommandsGetAll => {
				Store::Foundation::Vocabulary::IPC::Commands_Get_All
			},

			Self::CommandsGetCommands => {
				Store::Foundation::Vocabulary::IPC::Commands_Get_Commands
			},

			Self::CommandsExecute { .. } => {
				Store::Foundation::Vocabulary::IPC::Commands_Execute
			},

			Self::CommandsExecuteCommand { .. } => {
				Store::Foundation::Vocabulary::IPC::Commands_Execute_Command
			},

			Self::ConfigurationGet { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Get
			},

			Self::ConfigurationGetValue { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Get_Value
			},

			Self::ConfigurationInspect { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Inspect
			},

			Self::ConfigurationLookup { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Lookup
			},

			Self::ConfigurationOnDidChange => {
				Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change
			},

			Self::ConfigurationUpdate { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Update
			},

			Self::ConfigurationUpdateValue { .. } => {
				Store::Foundation::Vocabulary::IPC::Configuration_Update_Value
			},

			Self::DebugAddBreakpoints { .. } => {
				Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints
			},

			Self::DebugAsDebugSourceUri { .. } => {
				Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI
			},

			Self::DebugGetBreakpoints => {
				Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints
			},

			Self::DebugRemoveBreakpoints { .. } => {
				Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints
			},

			Self::DecorationsClear { .. } => {
				Store::Foundation::Vocabulary::IPC::Decorations_Clear
			},

			Self::DecorationsGetMany { .. } => {
				Store::Foundation::Vocabulary::IPC::Decorations_Get_Many
			},

			Self::DecorationsSet { .. } => {
				Store::Foundation::Vocabulary::IPC::Decorations_Set
			},

			Self::EnvironmentGet { .. } => {
				Store::Foundation::Vocabulary::IPC::Environment_Get
			},

			Self::GitCancel { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Cancel
			},

			Self::GitCheckout { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Checkout
			},

			Self::GitClone { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Clone
			},

			Self::GitExec { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Exec
			},

			Self::GitFetch { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Fetch
			},

			Self::GitIsAvailable { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Is_Available
			},

			Self::GitPull { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Pull
			},

			Self::GitPush { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Push
			},

			Self::GitRevListCount { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Rev_List_Count
			},

			Self::GitRevParse { .. } => {
				Store::Foundation::Vocabulary::IPC::Git_Rev_Parse
			},

			Self::KeybindingAdd { .. } => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Add
			},

			Self::KeybindingEvaluateWhen { .. } => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Evaluate_When
			},

			Self::KeybindingGetAll => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Get_All
			},

			Self::KeybindingLookup { .. } => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Lookup
			},

			Self::KeybindingRemove { .. } => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Remove
			},

			Self::KeybindingResolve { .. } => {
				Store::Foundation::Vocabulary::IPC::Keybinding_Resolve
			},

			Self::LocalPtyAcknowledgeDataEvent => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Acknowledge_Data_Event
			},

			Self::LocalPtyAcceptDetachInstanceReply => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Accept_Detach_Instance_Reply
			},

			Self::LocalPtyAttachToProcess { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Attach_To_Process
			},

			Self::LocalPtyClearBuffer { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer
			},

			Self::LocalPtyCreateProcess { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process
			},

			Self::LocalPtyDetachFromProcess { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Detach_From_Process
			},

			Self::LocalPtyDispose { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Dispose
			},

			Self::LocalPtyFreePortKillProcess { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Free_Port_Kill_Process
			},

			Self::LocalPtyGetBackendOS => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Backend_OS
			},

			Self::LocalPtyGetCwd { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Cwd
			},

			Self::LocalPtyGetDefaultSystemShell => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Default_System_Shell
			},

			Self::LocalPtyGetEnvironment => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Environment
			},

			Self::LocalPtyGetInitialCwd { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_Cwd
			},

			Self::LocalPtyGetLatency => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Latency
			},

			Self::LocalPtyGetPerformanceMarks => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Performance_Marks
			},

			Self::LocalPtyGetProfiles => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Profiles
			},

			Self::LocalPtyGetRevivedPtyNewId { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Revived_PTY_New_ID
			},

			Self::LocalPtyGetTerminalLayoutInfo => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Terminal_Layout_Info
			},

			Self::LocalPtyGetWslPath => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Get_WSL_Path
			},

			Self::LocalPtyInput { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Input
			},

			Self::LocalPtyInstallAutoReply { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Install_Auto_Reply
			},

			Self::LocalPtyListProcesses => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_List_Processes
			},

			Self::LocalPtyOrphanQuestionReply => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Orphan_Question_Reply
			},

			Self::LocalPtyProcessBinary { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Process_Binary
			},

			Self::LocalPtyRefreshProperty { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Refresh_Property
			},

			Self::LocalPtyRequestDetachInstance => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Request_Detach_Instance
			},

			Self::LocalPtyReviveTerminalProcesses { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Revive_Terminal_Processes
			},

			Self::LocalPtyReduceConnectionGraceTime => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Reduce_Connection_Grace_Time
			},

			Self::LocalPtyResize { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Resize
			},

			Self::LocalPtySendSignal { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal
			},

			Self::LocalPtySerializeTerminalState => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Serialize_Terminal_State
			},

			Self::LocalPtySetActive { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Active
			},

			Self::LocalPtySetCwd { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Cwd
			},

			Self::LocalPtySetInteracted { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Interacted
			},

			Self::LocalPtySetNextCommandId => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Next_Command_ID
			},

			Self::LocalPtySetParentWindow => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Parent_Window
			},

			Self::LocalPtySetShellIntegrationActive { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Shell_Integration_Active
			},

			Self::LocalPtySetTerminalLayoutInfo { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info
			},

			Self::LocalPtySetUnicodeVersion => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Unicode_Version
			},

			Self::LocalPtyShellExecutionEnd { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_End
			},

			Self::LocalPtyShellExecutionStart { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_Start
			},

			Self::LocalPtyShutdown { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown
			},

			Self::LocalPtyShutdownAll => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown_All
			},

			Self::LocalPtySpawn { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Spawn
			},

			Self::LocalPtyStart { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Start
			},

			Self::LocalPtyUninstallAllAutoReplies => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Uninstall_All_Auto_Replies
			},

			Self::LocalPtyUpdateIcon => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Icon
			},

			Self::LocalPtyUpdateProperty { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Property
			},

			Self::LocalPtyUpdateTitle => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Title
			},

			Self::LocalPtyWrite { .. } => {
				Store::Foundation::Vocabulary::IPC::Local_PTY_Write
			},

			Self::NotificationEndProgress { .. } => {
				Store::Foundation::Vocabulary::IPC::Notification_End_Progress
			},

			Self::NotificationShow { .. } => {
				Store::Foundation::Vocabulary::IPC::Notification_Show
			},

			Self::NotificationShowProgress { .. } => {
				Store::Foundation::Vocabulary::IPC::Notification_Show_Progress
			},

			Self::NotificationUpdateProgress { .. } => {
				Store::Foundation::Vocabulary::IPC::Notification_Update_Progress
			},

			Self::OutputAppendLine { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Append_Line
			},

			Self::OutputClear { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Clear
			},

			Self::OutputCreate { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Create
			},

			Self::OutputDispose { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Dispose
			},

			Self::OutputReplace { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Replace
			},

			Self::OutputShow { .. } => {
				Store::Foundation::Vocabulary::IPC::Output_Show
			},

			Self::ProgressBegin { .. } => {
				Store::Foundation::Vocabulary::IPC::Progress_Begin
			},

			Self::ProgressEnd { .. } => {
				Store::Foundation::Vocabulary::IPC::Progress_End
			},

			Self::ScmGetSourceControls => {
				Store::Foundation::Vocabulary::IPC::Scm_Get_Source_Controls
			},

			Self::ScmSetActiveProvider { .. } => {
				Store::Foundation::Vocabulary::IPC::Scm_Set_Active_Provider
			},

			Self::SearchCancel { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Cancel
			},

			Self::SearchClearCache => {
				Store::Foundation::Vocabulary::IPC::Search_Clear_Cache
			},

			Self::SearchFileSearch { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_File_Search
			},

			Self::SearchFindFiles { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Find_Files
			},

			Self::SearchFindInFiles { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Find_In_Files
			},

			Self::SearchOnDidChangeResult => {
				Store::Foundation::Vocabulary::IPC::Search_On_Did_Change_Result
			},

			Self::SearchSearchFile { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Search_File
			},

			Self::SearchSearchText { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Search_Text
			},

			Self::SearchTextSearch { .. } => {
				Store::Foundation::Vocabulary::IPC::Search_Text_Search
			},

			Self::StorageClose => {
				Store::Foundation::Vocabulary::IPC::Storage_Close
			},

			Self::StorageDelete { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Delete
			},

			Self::StorageGet { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Get
			},

			Self::StorageGetItems { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Get_Items
			},

			Self::StorageIsUsed { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Is_Used
			},

			Self::StorageKeys => {
				Store::Foundation::Vocabulary::IPC::Storage_Keys
			},

			Self::StorageLogStorage { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Log_Storage
			},

			Self::StorageOnDidChangeItems { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items
			},

			Self::StorageOptimize => {
				Store::Foundation::Vocabulary::IPC::Storage_Optimize
			},

			Self::StorageSet { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Set
			},

			Self::StorageUpdateItems { .. } => {
				Store::Foundation::Vocabulary::IPC::Storage_Update_Items
			},

			Self::TasksExecuteTask { .. } => {
				Store::Foundation::Vocabulary::IPC::Tasks_Execute_Task
			},

			Self::TasksGetTaskExecution { .. } => {
				Store::Foundation::Vocabulary::IPC::Tasks_Get_Task_Execution
			},

			Self::TasksGetTasks { .. } => {
				Store::Foundation::Vocabulary::IPC::Tasks_Get_Tasks
			},

			Self::ProcessGetArch => {
				Store::Foundation::Vocabulary::IPC::Process_Get_Arch
			},

			Self::ProcessGetCpuInfo => {
				Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info
			},

			Self::ProcessGetExecPath => {
				Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path
			},

			Self::ProcessGetMemoryInfo => {
				Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info
			},

			Self::ProcessGetPid => {
				Store::Foundation::Vocabulary::IPC::Process_Get_Pid
			},

			Self::ProcessGetPlatform => {
				Store::Foundation::Vocabulary::IPC::Process_Get_Platform
			},

			Self::TerminalCreate { .. } => {
				Store::Foundation::Vocabulary::IPC::Terminal_Create
			},

			Self::TerminalDispose { .. } => {
				Store::Foundation::Vocabulary::IPC::Terminal_Dispose
			},

			Self::TerminalHide { .. } => {
				Store::Foundation::Vocabulary::IPC::Terminal_Hide
			},

			Self::TerminalSendText { .. } => {
				Store::Foundation::Vocabulary::IPC::Terminal_Send_Text
			},

			Self::TerminalShow { .. } => {
				Store::Foundation::Vocabulary::IPC::Terminal_Show
			},

			Self::ThemesGetActive => {
				Store::Foundation::Vocabulary::IPC::Themes_Get_Active
			},

			Self::ThemesList => {
				Store::Foundation::Vocabulary::IPC::Themes_List
			},

			Self::ThemesSet { .. } => {
				Store::Foundation::Vocabulary::IPC::Themes_Set
			},

			Self::WindowGetActiveWindowCount => {
				Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count
			},

			Self::WindowSetTitle { .. } => {
				Store::Foundation::Vocabulary::IPC::Window_Set_Title
			},

			Self::WorkbenchGetConfiguration => {
				Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration
			},

			Self::WorkingCopyGetAllDirty => {
				Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty
			},

			Self::WorkingCopyGetDirtyCount => {
				Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count
			},

			Self::WorkingCopyIsDirty { .. } => {
				Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty
			},

			Self::WorkingCopySetDirty { .. } => {
				Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty
			},

			Self::WorkspacesAddFolder { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder
			},

			Self::WorkspacesAddRecentlyOpened { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Add_Recently_Opened
			},

			Self::WorkspacesAddWorkSpaceFolders { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders
			},

			Self::WorkspacesClearRecentlyOpened => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Clear_Recently_Opened
			},

			Self::WorkspacesCreateUntitledWorkspace => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace
			},

			Self::WorkspacesDeleteUntitledWorkspace { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace
			},

			Self::WorkspacesEnterWorkspace { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace
			},

			Self::WorkspacesGetDirtyWorkspaces => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces
			},

			Self::WorkspacesGetFolders => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders
			},

			Self::WorkspacesGetName => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name
			},

			Self::WorkspacesGetRecentlyOpened => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Recently_Opened
			},

			Self::WorkspacesGetWorkSpaceName => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name
			},

			Self::WorkspacesGetWorkspace => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace
			},

			Self::WorkspacesGetWorkspaceFolders => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders
			},

			Self::WorkspacesGetWorkspaceIdentifier => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier
			},

			Self::WorkspacesRemoveFolder { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder
			},

			Self::WorkspacesRemoveRecentlyOpened { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Recently_Opened
			},

			Self::WorkspacesRemoveWorkSpaceFolders { .. } => {
				Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders
			},
		}
	}
}
