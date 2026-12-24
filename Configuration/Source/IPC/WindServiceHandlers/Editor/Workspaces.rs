//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces: workspace mutation arms
//!
//! ## Contract
//!
//! - Schema index: declares `CreateUntitledWorkSpace`,
//!   `DeleteUntitledWorkSpace`, `EnterWorkSpace` and `WorkSpacesRouter`; holds
//!   no definition of its own.
//! - `MUST` route `.code-workspace` lifecycle mutations to the child that owns
//!   them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own creation,
//!   deletion, entry and routing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! Because: VS Code's
//! `vs/platform/workspaces/electron-main/workspacesManagementMainService.ts`
//! defines the workspace lifecycle commands.

/// Creates an empty untitled `.code-workspace` file and returns its identifier.
#[path = "Workspaces/CreateUntitledWorkSpace.rs"]
pub mod CreateUntitledWorkSpace;

/// Deletes an untitled `.code-workspace` file inside the app-data directory.
#[path = "Workspaces/DeleteUntitledWorkSpace.rs"]
pub mod DeleteUntitledWorkSpace;

/// Reads a `.code-workspace` file and enters that workspace.
#[path = "Workspaces/EnterWorkSpace.rs"]
pub mod EnterWorkSpace;

/// Routes `workspaces:*` commands to their handlers.
#[path = "Workspaces/WorkSpacesRouter.rs"]
pub mod WorkSpacesRouter;
