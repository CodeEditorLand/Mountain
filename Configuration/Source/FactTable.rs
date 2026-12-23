//! # LibraryMountain::FactTable: the Rest-fact tables as generic row sets
//!
//! ## Contract
//!
//! - `FactTable`: `const NAME`, `type Row` and `rows() -> &'static
//!   [Self::Row]`.
//! - `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle` and
//!   `EffectClaims`: marker types implementing `FactTable` for the five direct
//!   Rest-fact tables re-exported from `Tables`.
//! - `Freezes`: marker for the `Table!`-generated `Surface::Freezes` table.
//! - `Commands`, `Environment` and `Terminals`: markers for the other compiled
//!   `Generated/Rest` tables that expose a row slice (`Command::Registry::ALL`,
//!   `LandFixTier::ALL`, `Binary::Shutdown::Exit::TERMINALS`).
//! - `Rows::<Table>()`, `Walk::<Table>(Visit)`, `Find::<Table>(Key, Key_Of)`
//!   and `Count::<Table>()`: generic row slice, iteration, key lookup and
//!   count.
//! - `MUST` borrow every row from its generated store; only the adapters for
//!   the const-only generated files (`Constants`, `TauriConfig`, `Lifecycle`)
//!   list names, and their values are the generated constants.
//! - Refuses a missing key with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `Constants`, `TauriConfig` and `Lifecycle` are const-only generated files
//!   with no `Rows` slice; `FactTable` wraps their constants in adapter rows
//!   (`Constant_Row`, `Lifecycle_Row`). Adding a constant to those generated
//!   files still needs a matching adapter row here.
//! - `Find` scans linearly and uses the caller's key accessor; a table has no
//!   default key (callers pass `Row.Path`, `Row.Name` or `Row.0`).
//! - `Routes`, `EditorModel` and `TrackModel` are compiled `Generated/Rest`
//!   tables whose shapes are functions/structs rather than one row slice, so
//!   they have no `FactTable` impl.
//! - No caching: each call reads the store slice directly.

/// A Rest-derived fact table with a stable name and a row slice.
pub trait FactTable {
	/// Stable table name.
	const NAME:&'static str;

	/// One row in the table.
	type Row: 'static;

	/// Every row in the table, in declared order.
	fn rows() -> &'static [Self::Row];
}

/// One name/value row of a const-only generated Rest table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Constant_Row {
	/// Generated constant name.
	pub Name:&'static str,

	/// Generated constant value.
	pub Value:&'static str,
}

/// One lifecycle phase row of the const-only generated `Lifecycle` table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lifecycle_Row {
	/// Generated phase name.
	pub Name:&'static str,

	/// Generated phase number.
	pub Phase:u8,
}

/// Adapter rows for the const-only `Constants` table.
const CONSTANT_ROWS:&[Constant_Row] = &[
	Constant_Row {
		Name:"ManagedSettingsMacOS",

		Value:crate::Tables::Constants::ManagedSettingsMacOS,
	},
	Constant_Row {
		Name:"ManagedSettingsLinux",

		Value:crate::Tables::Constants::ManagedSettingsLinux,
	},
	Constant_Row {
		Name:"ManagedSettingsWindowsVendor",

		Value:crate::Tables::Constants::ManagedSettingsWindowsVendor,
	},
	Constant_Row {
		Name:"FolderConfigFolderName",

		Value:crate::Tables::Constants::FolderConfigFolderName,
	},
	Constant_Row {
		Name:"FolderSettingsName",

		Value:crate::Tables::Constants::FolderSettingsName,
	},
	Constant_Row {
		Name:"FolderSettingsPath",

		Value:crate::Tables::Constants::FolderSettingsPath,
	},
	Constant_Row {
		Name:"ExtensionsConfig",

		Value:crate::Tables::Constants::ExtensionsConfig,
	},
	Constant_Row {
		Name:"DisabledExtensionsStoragePath",

		Value:crate::Tables::Constants::DisabledExtensionsStoragePath,
	},
	Constant_Row {
		Name:"EnabledExtensionsStoragePath",

		Value:crate::Tables::Constants::EnabledExtensionsStoragePath,
	},
	Constant_Row {
		Name:"ManagedSettingsFileName",

		Value:crate::Tables::Constants::ManagedSettingsFileName,
	},
];

/// Adapter rows for the const-only `TauriConfig` table.
const TAURI_CONFIG_ROWS:&[Constant_Row] = &[
	Constant_Row {
		Name:"Identifier",

		Value:crate::Tables::TauriConfig::Identifier,
	},
	Constant_Row {
		Name:"ProductName",

		Value:crate::Tables::TauriConfig::ProductName,
	},
	Constant_Row { Name:"Version", Value:crate::Tables::TauriConfig::Version },
	Constant_Row {
		Name:"ExternalBinNode",

		Value:crate::Tables::TauriConfig::ExternalBinNode,
	},
];

/// Adapter rows for the const-only `Lifecycle` table.
const LIFECYCLE_ROWS:&[Lifecycle_Row] = &[
	Lifecycle_Row { Name:"Starting", Phase:crate::Tables::Lifecycle::Starting },
	Lifecycle_Row { Name:"Ready", Phase:crate::Tables::Lifecycle::Ready },
	Lifecycle_Row { Name:"Restored", Phase:crate::Tables::Lifecycle::Restored },
	Lifecycle_Row {
		Name:"Eventually",

		Phase:crate::Tables::Lifecycle::Eventually,
	},
];

/// Marker for the `Tables::AgentDirectories` Rest-fact table.
pub struct AgentDirectories;

impl FactTable for AgentDirectories {
	const NAME:&'static str = "AgentDirectories";

	type Row = crate::Tables::AgentDirectories::Row;

	fn rows() -> &'static [Self::Row] { crate::Tables::AgentDirectories::Rows }
}

/// Marker for the `Tables::Constants` Rest-fact table.
pub struct Constants;

impl FactTable for Constants {
	const NAME:&'static str = "Constants";

	type Row = Constant_Row;

	fn rows() -> &'static [Self::Row] { CONSTANT_ROWS }
}

/// Marker for the `Tables::TauriConfig` Rest-fact table.
pub struct TauriConfig;

impl FactTable for TauriConfig {
	const NAME:&'static str = "TauriConfig";

	type Row = Constant_Row;

	fn rows() -> &'static [Self::Row] { TAURI_CONFIG_ROWS }
}

/// Marker for the `Tables::Lifecycle` Rest-fact table.
pub struct Lifecycle;

impl FactTable for Lifecycle {
	const NAME:&'static str = "Lifecycle";

	type Row = Lifecycle_Row;

	fn rows() -> &'static [Self::Row] { LIFECYCLE_ROWS }
}

/// Marker for the `Tables::EffectClaims` Rest-fact table.
pub struct EffectClaims;

impl FactTable for EffectClaims {
	const NAME:&'static str = "EffectClaims";

	type Row = (&'static str, &'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::Tables::EffectClaims::Rows }
}

/// Marker for the `Table!`-generated `Surface::Freezes` table.
pub struct Freezes;

impl FactTable for Freezes {
	const NAME:&'static str = crate::Surface::Freezes::TABLE;

	type Row = (
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
	);

	fn rows() -> &'static [Self::Row] { crate::Surface::Freezes::ALL }
}

/// Marker for the generated `Command::Registry::ALL` Rest table.
pub struct Commands;

impl FactTable for Commands {
	const NAME:&'static str = "Commands";

	type Row = (&'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::Command::Registry::ALL }
}

/// Marker for the generated `LandFixTier::ALL` Rest table.
pub struct Environment;

impl FactTable for Environment {
	const NAME:&'static str = "Environment";

	type Row = (&'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::LandFixTier::ALL }
}

/// Marker for the generated `Binary::Shutdown::Exit::TERMINALS` Rest table.
pub struct Terminals;

impl FactTable for Terminals {
	const NAME:&'static str = "Terminals";

	type Row = (
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static [&'static str],
		&'static str,
	);

	fn rows() -> &'static [Self::Row] {
		crate::Binary::Shutdown::Exit::TERMINALS
	}
}

/// Every row of `Table`, in declared order.
pub fn Rows<Table:FactTable>() -> &'static [Table::Row] { Table::rows() }

/// Visits every row of `Table` in declared order.
pub fn Walk<Table:FactTable>(mut Visit:impl FnMut(&'static Table::Row)) {
	for Row in Table::rows() {
		Visit(Row);
	}
}

/// Returns the first row of `Table` whose key equals `Key`.
pub fn Find<Table:FactTable>(
	Key:&str,

	Key_Of:impl Fn(&'static Table::Row) -> &'static str,
) -> Option<&'static Table::Row> {
	for Row in Table::rows() {
		if Key_Of(Row) == Key {
			return Some(Row);
		}
	}

	None
}

/// Whether `Table` has a row whose key equals `Key`.
pub fn Contains<Table:FactTable>(
	Key:&str,

	Key_Of:impl Fn(&'static Table::Row) -> &'static str,
) -> bool {
	Find::<Table>(Key, Key_Of).is_some()
}

/// Returns the row count of `Table`.
pub fn Count<Table:FactTable>() -> usize { Table::rows().len() }
