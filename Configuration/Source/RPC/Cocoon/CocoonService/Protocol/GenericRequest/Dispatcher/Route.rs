//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Dispatcher::Route: dispatch target

/// Dispatch target for one generic-request method name (aliases share a
/// variant).
#[derive(Clone, Copy)]
pub(super) enum Enum {

	/// Read a file by path (`fs.readFile`, `File_Read`).
	FSReadFile,

	/// Write a file by path (`fs.writeFile`, `File_Write`).
	FSWriteFile,

	/// Stat a path (`fs.stat`, `File_Stat`).
	FSStat,

	/// List a directory with types (`fs.listDir`, `fs.readdir`,
	/// `File_Readdir`).
	FSReaddir,

	/// Create a directory tree (`fs.createDir`, `File_Mkdir`).
	FSCreateDir,

	/// Delete a file or directory tree (`fs.delete`, `File_Delete`).
	FSDelete,

	/// Rename or move a path (`fs.rename`, `File_Move`).
	FSRename,

	/// Execute a registered command via `Commands::Execute`.
	CommandsExecute,

	/// Execute a registered command via `Commands::ExecuteCommand`.
	ExecuteCommand,

	/// Unregister a command via `Commands::UnregisterCommand`.
	UnregisterCommand,

	/// Register a command via `Commands::RegisterCommand`.
	RegisterCommand,

	/// List registered commands via `Commands::GetCommands`.
	GetCommands,

	/// Show an open-file dialog.
	ShowOpenDialog,

	/// Show a save-file dialog.
	ShowSaveDialog,

	/// Show a text-input dialog.
	ShowInputBox,

	/// Open a URL through the native shell.
	OpenExternal,

	/// Show a document in the editor.
	ShowTextDocument,

	/// Show an information message.
	ShowInformation,

	/// Show a warning message.
	ShowWarning,

	/// Show an error message.
	ShowError,

	/// Show a message with an explicit severity via `ShowMessageRequest`.
	ShowMessage,

	/// Create a status-bar item.
	CreateStatusBarItem,

	/// Set a status-bar item's text.
	SetStatusBarText,

	/// Create a webview panel.
	CreateWebviewPanel,

	/// Set a webview panel's HTML.
	SetWebviewHTML,

	/// Find files in the workspace.
	FindFiles,

	/// Search text in workspace files.
	FindTextInFiles,

	/// Open a document.
	OpenDocument,

	/// Save all open documents.
	SaveAll,

	/// Apply a workspace edit.
	ApplyEdit,

	/// Read a secret.
	GetSecret,

	/// Store a secret.
	StoreSecret,

	/// Delete a secret.
	DeleteSecret,

	/// Read a MainThread password.
	GetPassword,

	/// Store a MainThread password.
	SetPassword,

	/// Delete a MainThread password.
	DeletePassword,

	/// Read a file by URI.
	ReadFileURI,

	/// Write a file by URI.
	WriteFileURI,

	/// Stat a path by URI.
	StatURI,

	/// List a directory by URI.
	ReaddirURI,

	/// Copy a file or directory.
	Copy,

	/// Prepare a call-hierarchy root.
	CallHierarchy,

	/// Prepare a type-hierarchy root.
	TypeHierarchy,

	/// Acknowledge a MainThread provider registration or unregistration.
	ProviderAcknowledge,

	/// Store or remove an extHost task provider handle and task type.
	TaskProvider,

	/// Persist or remove a decoration/text-document-content provider handle and
	/// acknowledge the boundary call.
	ProviderBoundary,

	/// Record an extension file-system provider registration.
	RegisterFileSystemProvider,

	/// Remove an extension file-system provider registration.
	UnregisterFileSystemProvider,

	/// Resolve a MainThread external URI to `URIComponents`.
	AsExternalURI,

	/// Acknowledge a MainThread decoration change notification.
	DecorationsChanged,

	/// Forward `MainThreadLanguagesShape.$computeFullSyntaxHighlighting` to
	/// Sky.
	ComputeFullSyntaxHighlighting,

	/// Forward `MainThreadLanguagesShape.$tokensAtPosition` to Sky.
	TokensAtPosition,
}
