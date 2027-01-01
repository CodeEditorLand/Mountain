//! # LibraryMountain::FactTable::Tables::Generated: compiled generated table markers
//!
//! ## Contract
//!
//! - `Freezes::GeneratedFreezes`: marker for the `Table!`-generated
//!   `Surface::Freezes` table.
//! - `Commands::GeneratedCommands`, `Environment::GeneratedEnvironment` and
//!   `Terminals::GeneratedTerminalsRow`: markers for the other compiled
//!   `Generated/Rest` tables that expose a row slice (`Command::Registry::ALL`,
//!   `LandFixTier::ALL`, `Binary::Shutdown::Exit::TERMINALS`).
//!
//! ## Limits
//!
//! - `Routes`, `EditorModel` and `TrackModel` are compiled `Generated/Rest`
//!   tables whose shapes are functions/structs rather than one row slice, so
//!   they have no `FactTable` impl.
//! - Nothing at this level: declaration file; the children own each marker.

pub mod Commands;

pub mod Environment;

pub mod Freezes;

pub mod Terminals;
