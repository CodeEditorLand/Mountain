//! # LibraryMountain::IPC::WindServiceHandlers::Model: model and textFile handler index
//!
//! ## Contract
//!
//! - `MUST` declare the model and textFile handler children `ModelClose`,
//!   `ModelGet`, `ModelGetAll`, `ModelOpen`, `ModelRevert`,
//!   `ModelSetEncoding`, `ModelSetReadonly`, `ModelUpdateContent`,
//!   `TextfileRead`, `TextfileSave`, `TextfileWrite` and `ModelRouter`.
//! - `ModelRouter` resolves to `Model/ModelRouter.rs` under
//!   `Capability/DocumentService` and to `Model/ModelRouterOff.rs` otherwise
//!   (mechanism: `#[Rail::when]`/`#[Rail::unless]`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ModelClose;

pub mod ModelGet;

pub mod ModelGetAll;

pub mod ModelOpen;

pub mod ModelRevert;

pub mod ModelSetEncoding;

pub mod ModelSetReadonly;

pub mod ModelUpdateContent;

pub mod TextfileRead;

pub mod TextfileSave;

pub mod TextfileWrite;

#[Rail::when("Capability/DocumentService")]
pub mod ModelRouter;

#[Rail::unless("Capability/DocumentService")]
#[path = "Model/ModelRouterOff.rs"]
pub mod ModelRouter;
