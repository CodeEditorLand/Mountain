//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Folders: workspace folder methods
//!
//! Router for the workspace-folder info, name, configuration, root
//! path, folder lookup, relative path, folder update and remote exec
//! server methods; each child owns one trait method implementation.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod GetWorkSpaceFoldersInfo;

pub mod GetWorkSpaceFolderInfo;

pub mod GetWorkSpaceName;

pub mod GetWorkSpaceConfigurationPath;

pub mod GetWorkSpaceFile;

pub mod GetRootPath;

pub mod GetWorkSpaceFolder;

pub mod AsRelativePath;

pub mod GetWorkSpaceFolders;

pub mod ResolveWorkSpaceFolder;

pub mod UpdateWorkspaceFolders;

pub mod GetRemoteExecServer;
