//! # Workspace-file IPC handlers (`workspaces:*` mutation arms)
//!
//! Atomic handlers for the `.code-workspace` lifecycle commands that
//! mutate state. Read-only `workspaces:*` arms (identifier derivation,
//! recently-opened bookkeeping) are delegated through WorkSpacesRouter.
//!
//! VS Code reference: `vs/platform/workspaces/electron-main/
//! workspacesManagementMainService.ts`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateUntitledWorkSpace;

pub mod DeleteUntitledWorkSpace;

pub mod EnterWorkSpace;

pub mod WorkSpacesRouter;
