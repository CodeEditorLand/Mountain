//! # TrackTest::Derivation::Chain: the dispatch sequence and decline convention
//!
//! ## Contract
//!
//! - Declares the chain assertions: `KeepsTheDispatchSequence`,
//!   `MarksTheShimAsTheOnlyDecliningDomain` and
//!   `TheDispatchChainShadowsNothing`.

pub mod KeepsTheDispatchSequence;

pub mod MarksTheShimAsTheOnlyDecliningDomain;

pub mod TheDispatchChainShadowsNothing;
