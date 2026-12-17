//! # Mountain::IPC::WindServiceHandlers::Model: model registry and textFile handlers
//!
//! ## What this is
//!
//! Two related responsibilities sharing the dispatcher family: `Model*` (Monaco
//! text-model registry backed by `ApplicationState.Feature.Documents` so state
//! survives webview reloads) and `Textfile*` (disk-only paths bypassing the
//! registry for tooling reads and the save round-trip). It declares
//! `ModelClose`, `ModelGet`, `ModelGetAll`, `ModelOpen`, `ModelUpdateContent`,
//! `TextfileRead`, `TextfileSave`, `TextfileWrite` and `ModelRouter` (selected
//! by `Capability/DocumentService`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ModelClose;

pub mod ModelGet;

pub mod ModelGetAll;

pub mod ModelOpen;

pub mod ModelUpdateContent;

pub mod TextfileRead;

pub mod TextfileSave;

pub mod TextfileWrite;

#[LandRail::when("Capability/DocumentService")]
pub mod ModelRouter;

#[LandRail::unless("Capability/DocumentService")]
#[path = "Model/ModelRouterOff.rs"]
pub mod ModelRouter;
