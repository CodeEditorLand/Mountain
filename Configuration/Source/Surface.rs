//! # Surface: the derived tables, each a store and a walker
//!
//! ## Contract
//!
//! - `Table_Module` (`Table_Module!(<Name>)`): declares `pub mod <Name>` and
//!   includes `Generated/Rest/<Name>.rs` with `non_upper_case_globals` allowed.
//! - `Table` (`Table!`): expands a table's `Rows` (literal or `Build_All()`
//!   over the packed pool and columns) into `TABLE`, `DIGEST`, `COUNT`, `ALL`,
//!   `Walk` and the lookup selected by `Lookup`.
//! - `Table_Lookup` (`Table_Lookup!`): emits `Known`, `Find`, `For` or nothing
//!   for `None`.
//! - `MUST` take every table row from the generated store, never a handwritten
//!   list.
//! - Refuses a missing generated file at compile time (mechanism: `include!`).
//!
//! ## Limits
//!
//! - Does not derive rows or verify a digest; the build script writes
//!   `Generated/Rest/<Name>.rs`, and the settlement loop folds the expanded
//!   text back (`Fold_Registry`) until the set settles.
//!
//! ## Hierarchy
//!
//! - `Table`: the table walker macro.
//! - `Table_Lookup`: the lookup macro.
//! - `Table_Module`: the table module macro.

#[macro_use]
pub mod Table;

#[macro_use]
pub mod Table_Lookup;

#[macro_use]
pub mod Table_Module;

// Only `Freezes` is compiled through this macro (read by `InitializationData`);
// the other ledger tables (`Consumers`, `Schemas`, `Mined`, ...) are generated
// into `Generated/Rest/` for the store and the gates and are not compiled here.
// `Events` rows stay canonical in `Target/Knowledge.redb` and have no
// `Generated/Rest/Events.rs` mirror. Other `Generated/Rest/` tables that ARE
// compiled are included
// directly by their owners: `AgentDirectories`, `Constants`, `TauriConfig`,
// `Lifecycle`, `EffectClaims` in `Tables`; `Commands`/`Routes` in
// `Command/Registry.rs`; `EditorModel` in `Editor.rs`; `TrackModel` in
// `Track/Projection.rs`; `Environment` in `LandFixTier.rs`; `Terminals` in
// `Binary/Shutdown/Exit.rs`.
Table_Module!(Freezes);

/// Legacy family queries projected from the canonical SurfaceDescriptor rows.
pub mod Projection;
