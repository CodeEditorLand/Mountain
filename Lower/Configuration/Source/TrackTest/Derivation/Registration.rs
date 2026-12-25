//! # TrackTest::Derivation::Registration: the registration table and emission
//!
//! ## Contract
//!
//! - Declares the registration assertions:
//!   `StatesTheRegistrationPredicateAsAConjunction`,
//!   `DerivesAllThirtySevenRegistrationsInSourceOrder`,
//!   `ReadsTheRegistrationTableAsTheDeclaredOperations`,
//!   `EmitsValidRustWithEveryRegistration`,
//!   `ReproducesIdenticallyOnUnchangedInput` and
//!   `DoesNotRouteAnUnclaimedOperation`.

pub mod StatesTheRegistrationPredicateAsAConjunction;

pub mod DerivesAllThirtySevenRegistrationsInSourceOrder;

pub mod ReadsTheRegistrationTableAsTheDeclaredOperations;

pub mod EmitsValidRustWithEveryRegistration;

pub mod ReproducesIdenticallyOnUnchangedInput;

pub mod DoesNotRouteAnUnclaimedOperation;
