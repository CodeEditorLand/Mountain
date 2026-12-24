//! # TrackTest::Protocol::Wire: the wire reader proofs
//!
//! ## Contract
//!
//! - Declares the wire assertions.

pub mod ReconcilesTheChannelTableWithTheDispatch;

pub mod DerivesTheFileTypeContract;

pub mod InventoriesTheStaticValuesOfAFile;

pub mod ComparesTheWireSetWithTheCaller;

pub mod ReadsTheDispatchArmsInsteadOfScanningText;

pub mod ReconcilesEmittedEventsWithTheRegistry;

pub mod ReadsTheSchedulerLanesFromTheirTable;
