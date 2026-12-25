//! # LibraryMountain::ApplicationState::DTO::Surface: UI surface DTOs
//!
//! ## Contract
//!
//! - Declares `OutputChannelStateDTO`, `TerminalStateDTO`, `TreeViewStateDTO`,
//!   `WebviewStateDTO` and `WindowStateDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each DTO.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OutputChannelStateDTO;

pub mod TerminalStateDTO;

pub mod TreeViewStateDTO;

pub mod WebviewStateDTO;

pub mod WindowStateDTO;
