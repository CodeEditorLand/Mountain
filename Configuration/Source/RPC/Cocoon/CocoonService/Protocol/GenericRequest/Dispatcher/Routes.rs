//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Dispatcher::Routes: method-name route table

/// Lazy method-name and alias table mapping wire names to `Route` variants.
pub(super) static Const:Lazy<HashMap<&'static str, Route>> = Lazy::new(|| {
	HashMap::from([
		// ---- File System ---- (Cocoon FileSystemService uses these paths)
		("fs.readFile", Route::FsReadFile),
		(Store::Foundation::Vocabulary::IPC::File_Read, Route::FsReadFile),
		("fs.writeFile", Route::FsWriteFile),
		(Store::Foundation::Vocabulary::IPC::File_Write, Route::FsWriteFile),
		("fs.stat", Route::FsStat),
		(Store::Foundation::Vocabulary::IPC::File_Stat, Route::FsStat),
		("fs.listDir", Route::FsReaddir),
		("fs.readdir", Route::FsReaddir),
		(Store::Foundation::Vocabulary::IPC::File_Readdir, Route::FsReaddir),
		("fs.createDir", Route::FsCreateDir),
		(Store::Foundation::Vocabulary::IPC::File_Mkdir, Route::FsCreateDir),
		("fs.delete", Route::FsDelete),
		(Store::Foundation::Vocabulary::IPC::File_Delete, Route::FsDelete),
		("fs.rename", Route::FsRename),
		(Store::Foundation::Vocabulary::IPC::File_Move, Route::FsRename),
		// ---- Commands ----
		("commands.execute", Route::CommandsExecute),
		("executeCommand", Route::ExecuteCommand),
		("unregisterCommand", Route::UnregisterCommand),
		("registerCommand", Route::RegisterCommand),
		("getCommands", Route::GetCommands),
		// ---- Window dialogs (Window.ts method names) ----
		("UserInterface.ShowOpenDialog", Route::ShowOpenDialog),
		("UserInterface.ShowSaveDialog", Route::ShowSaveDialog),
		("UserInterface.ShowInputBox", Route::ShowInputBox),
		("showOpenDialog", Route::ShowOpenDialog),
		("showSaveDialog", Route::ShowSaveDialog),
		("showInputBox", Route::ShowInputBox),
		// ---- Messages (MainThread and VSCodeAPI aliases) ----
		("showMessage", Route::ShowMessage),
		("UserInterface.ShowMessage", Route::ShowMessage),
		("showInformationMessage", Route::ShowInformation),
		("showWarningMessage", Route::ShowWarning),
		("showErrorMessage", Route::ShowError),
		// ---- Native shell operations ----
		("openExternal", Route::OpenExternal),
		// ---- Window (Cocoon MountaingRPCClient format) ----
		("showTextDocument", Route::ShowTextDocument),
		("showInformation", Route::ShowInformation),
		("showWarning", Route::ShowWarning),
		("showError", Route::ShowError),
		("createStatusBarItem", Route::CreateStatusBarItem),
		("setStatusBarText", Route::SetStatusBarText),
		("createWebviewPanel", Route::CreateWebviewPanel),
		("setWebviewHtml", Route::SetWebviewHTML),
		("setHtml", Route::SetWebviewHTML),
		// ---- Workspace (Cocoon MountaingRPCClient format) ----
		("findFiles", Route::FindFiles),
		("findTextInFiles", Route::FindTextInFiles),
		("openDocument", Route::OpenDocument),
		("saveAll", Route::SaveAll),
		("applyEdit", Route::ApplyEdit),
		// ---- Secret Storage (Cocoon MountaingRPCClient format) ----
		("getSecret", Route::GetSecret),
		("storeSecret", Route::StoreSecret),
		("deleteSecret", Route::DeleteSecret),
		// ---- MainThread SecretState names ----
		("getPassword", Route::GetPassword),
		("setPassword", Route::SetPassword),
		("deletePassword", Route::DeletePassword),
		// ---- FS aliases (Cocoon MountaingRPCClient uses different key names)
		("readFile", Route::ReadFileURI),
		("writeFile", Route::WriteFileURI),
		("stat", Route::StatURI),
		("readdir", Route::ReaddirURI),
		("createDirectory", Route::FsCreateDir),
		("mkdir", Route::FsCreateDir),
		("fs.mkdir", Route::FsCreateDir),
		("delete", Route::FsDelete),
		("rename", Route::FsRename),
		("copy", Route::Copy),
		("fs.copy", Route::Copy),
		// ---- MainThread provider boundaries ----
		("registerUriHandler", Route::ProviderAcknowledge),
		("unregisterUriHandler", Route::ProviderAcknowledge),
		("MainThreadUrlsShape.registerUriHandler", Route::ProviderAcknowledge),
		(
			"MainThreadUrlsShape.unregisterUriHandler",
			Route::ProviderAcknowledge,
		),
		("registerFileDecorationProvider", Route::ProviderBoundary),
		("registerDecorationProvider", Route::ProviderBoundary),
		("unregisterDecorationProvider", Route::ProviderBoundary),
		("unregisterFileDecorationProvider", Route::ProviderBoundary),
		(
			"MainThreadDecorationsShape.registerDecorationProvider",
			Route::ProviderBoundary,
		),
		(
			"MainThreadDecorationsShape.unregisterDecorationProvider",
			Route::ProviderBoundary,
		),
		("registerTextDocumentContentProvider", Route::ProviderBoundary),
		("unregisterTextDocumentContentProvider", Route::ProviderBoundary),
		("registerTextContentProvider", Route::ProviderBoundary),
		("unregisterTextContentProvider", Route::ProviderBoundary),
		(
			"MainThreadDocumentContentProvidersShape.registerTextContentProvider",
			Route::ProviderBoundary,
		),
		(
			"MainThreadDocumentContentProvidersShape.unregisterTextContentProvider",
			Route::ProviderBoundary,
		),
		("registerTaskProvider", Route::TaskProvider),
		("unregisterTaskProvider", Route::TaskProvider),
		("MainThreadTaskShape.registerTaskProvider", Route::TaskProvider),
		("MainThreadTaskShape.unregisterTaskProvider", Route::TaskProvider),
		("registerFileSystemProvider", Route::RegisterFileSystemProvider),
		("unregisterProvider", Route::UnregisterFileSystemProvider),
		("unregisterFileSystemProvider", Route::UnregisterFileSystemProvider),
		(
			"MainThreadLanguageModelsShape.unregisterProvider",
			Route::UnregisterFileSystemProvider,
		),
		(
			"MainThreadFileSystemShape.registerFileSystemProvider",
			Route::RegisterFileSystemProvider,
		),
		(
			"MainThreadFileSystemShape.unregisterProvider",
			Route::UnregisterFileSystemProvider,
		),
		// ---- MainThread decoration change and external URI ----
		("MainThreadDecorationsShape.onDidChange", Route::DecorationsChanged),
		// Relay strips the `$` from MainThreadDecorationsShape.$onDidChange
		// and `onDidChange` is not one of the ambiguous names, so the wire
		// arrives bare. Route it to the same decoration-change forwarder.
		("onDidChange", Route::DecorationsChanged),
		("asExternalUri", Route::AsExternalUri),
		("MainThreadWindowShape.asExternalUri", Route::AsExternalUri),
		// ---- Call Hierarchy / Type Hierarchy ----
		("$provideCallHierarchyItems", Route::CallHierarchy),
		("prepareCallHierarchy", Route::CallHierarchy),
		("$provideTypeHierarchyItems", Route::TypeHierarchy),
		("prepareTypeHierarchy", Route::TypeHierarchy),
	])
});

use std::collections::HashMap;

use once_cell::sync::Lazy;

use super::Route::Enum as Route;
