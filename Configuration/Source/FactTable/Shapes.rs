//! # LibraryMountain::FactTable::Shapes: adapter row shapes
//!
//! ## Contract
//!
//! - `Constant_Row::ShapesConstant_Row`: one name/value row of a const-only
//!   generated Rest table.
//! - `Lifecycle_Row::ShapesLifecycle_Row`: one lifecycle phase row of the
//!   const-only generated `Lifecycle` table.
//!
//! ## Limits
//!
//! - `Constants`, `TauriConfig` and `Lifecycle` are const-only generated files
//!   with no `Rows` slice; `FactTable` wraps their constants in adapter rows
//!   (`Constant_Row`, `Lifecycle_Row`). Adding a constant to those generated
//!   files still needs a matching adapter row in `Adapters`.
//! - Nothing at this level: declaration file; the children own each shape.

pub mod Constant_Row;

pub mod Lifecycle_Row;
