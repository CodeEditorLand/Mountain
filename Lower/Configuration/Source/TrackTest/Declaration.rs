//! # TrackTest::Declaration: the declaration-reader fixtures
//!
//! ## Contract
//!
//! - Declares the table and claim-table fixtures and refusals.

pub mod RefusesADecliningStepWithoutTheDeclaration;

pub mod RefusesADeclarationWithoutTheDecliningStep;

pub mod RefusesAnUnreadableRegistrationRow;

pub mod RefusesADuplicateRegistrationWire;

pub mod ReadsATableInSourceOrder;

pub mod ReadsTheEffectClaimTable;

pub mod RefusesAnUnreadableClaimRow;

pub mod RefusesMissingEffectClaims;

pub mod ReadsEffectClaimCallsThroughTheTable;
