//! # TrackTest::Derivation::Registration: the registration table and emission
//!
//! ## Contract
//!
//! - Declares the registration assertions:
//!   `StatesTheRegistrationPredicateAsAConjunction`,
//!   `DerivesRegistrationsInSourceOrder`,
//!   `ReadsTheRegistrationTableAsTheDeclaredOperations`,
//!   `EmitsValidRustWithEveryRegistration`,
//!   `ReproducesIdenticallyOnUnchangedInput` and
//!   `DoesNotRouteAnUnclaimedOperation`.

pub mod StatesTheRegistrationPredicateAsAConjunction;

pub mod DerivesRegistrationsInSourceOrder;

pub mod ReadsTheRegistrationTableAsTheDeclaredOperations;

pub mod EmitsValidRustWithEveryRegistration;

pub mod ReproducesIdenticallyOnUnchangedInput;

pub mod DoesNotRouteAnUnclaimedOperation;
