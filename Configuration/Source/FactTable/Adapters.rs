//! # LibraryMountain::FactTable::Adapters: const-only table adapter rows
//!
//! ## Contract
//!
//! - `Constant_Rows::Const`, `TauriConfig_Rows::Const` and
//!   `Lifecycle_Rows::Const`: the adapter rows for the const-only generated
//!   `Constants`, `TauriConfig` and `Lifecycle` tables, whose values are the
//!   generated constants.
//! - `MUST` list names only where the generated file has no `Rows` slice; every
//!   value is the generated constant.
//!
//! ## Limits
//!
//! - Adding a constant to those generated files still needs a matching adapter
//!   row here.
//! - Nothing at this level: declaration file; the children own each row table.

pub mod Constant_Rows;

pub mod Lifecycle_Rows;

pub mod TauriConfig_Rows;
