//! # LibraryMountain::FactTable: the Rest-fact tables as generic row sets
//!
//! ## Contract
//!
//! - `Contract::Trait::Trait`: `const NAME`, `type Row` and `rows() -> &'static
//!   [Self::Row]`.
//! - `Tables::Rest::AgentDirectories::RestAgentDirectories`,
//!   `Tables::Rest::Constants::RestConstants`,
//!   `Tables::Rest::TauriConfig::TauriConfiguration` and
//!   `Tables::Rest::Lifecycle::RestLifecycle`: marker types implementing
//!   `Contract::Trait::Trait` for the four direct Rest-fact tables re-exported
//!   from `Tables`.
//! - `Tables::Generated::Freezes::GeneratedFreezes`: marker for the
//!   `Table!`-generated `Surface::Freezes` table.
//! - `Tables::Generated::Commands::GeneratedCommands`,
//!   `Tables::Generated::Environment::GeneratedEnvironment` and
//!   `Tables::Generated::Terminals::GeneratedTerminalsRow`: markers for the
//!   other compiled `Generated/Rest` tables that expose a row slice
//!   (`Command::Registry::ALL`, `LandFixTier::ALL`,
//!   `Binary::Shutdown::Exit::TERMINALS`).
//! - `Contract::Rows::Fn::<Table>()`, `Contract::Walk::Fn::<Table>(Visit)`,
//!   `Contract::Find::Fn::<Table>(Key, Key_Of)`,
//!   `Contract::Contains::Fn::<Table>(Key, Key_Of)` and
//!   `Contract::Count::Fn::<Table>()`: generic row slice, iteration, key
//!   lookup, membership and count.
//! - `MUST` borrow every row from its generated store; only the adapters for
//!   the const-only generated files (`Constants`, `TauriConfig`, `Lifecycle`)
//!   list names, and their values are the generated constants.
//! - Refuses a missing key with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `Constants`, `TauriConfig` and `Lifecycle` are const-only generated files
//!   with no `Rows` slice; `FactTable` wraps their constants in adapter rows
//!   (`Shapes::Constant_Row`, `Shapes::Lifecycle_Row`). Adding a constant to
//!   those generated files still needs a matching adapter row in `Adapters`.
//! - `Find` scans linearly and uses the caller's key accessor; a table has no
//!   default key (callers pass `Row.Path`, `Row.Name` or `Row.0`).
//! - `Routes`, `EditorModel` and `TrackModel` are compiled `Generated/Rest`
//!   tables whose shapes are functions/structs rather than one row slice, so
//!   they have no `FactTable` impl.
//! - No caching: each call reads the store slice directly.
//!
//! ## Hierarchy
//!
//! - `Contract`: the trait and generic queries.
//! - `Shapes`: adapter row shapes.
//! - `Adapters`: const-only table adapter rows.
//! - `Tables`: `Rest` and `Generated` markers.

pub mod Adapters;

pub mod Contract;

pub mod Shapes;

pub mod Tables;
