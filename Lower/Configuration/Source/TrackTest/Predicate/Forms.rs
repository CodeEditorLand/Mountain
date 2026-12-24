//! # TrackTest::Predicate::Forms: the predicate form reader proofs
//!
//! ## Contract
//!
//! - Declares the form assertions.

pub mod AcceptsAPrefixOnTheMethodBinding;

pub mod RefusesAPrefixOnAnotherReceiver;

pub mod RefusesAPrefixWithTheWrongArity;

pub mod RefusesAMatchWhoseWildcardAccepts;

pub mod ReadsAMatchWhoseWildcardRejects;

pub mod APrefixRejectsANameItDoesNotCover;
