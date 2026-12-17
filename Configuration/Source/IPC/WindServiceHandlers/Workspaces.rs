//! # Mountain::IPC::WindServiceHandlers::Workspaces: workspace mutation arms
//!
//! ## What this is
//!
//! Atomic handlers for the `.code-workspace` lifecycle commands that mutate
//! state (`CreateUntitledWorkSpace`, `DeleteUntitledWorkSpace`,
//! `EnterWorkSpace`, `WorkSpacesRouter`); read-only `workspaces:*` arms
//! delegate through `WorkSpacesRouter`. VS Code reference:
//! `vs/platform/workspaces/electron-main/workspacesManagementMainService.ts`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   mutations.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateUntitledWorkSpace;

pub mod DeleteUntitledWorkSpace;

pub mod EnterWorkSpace;

pub mod WorkSpacesRouter;
