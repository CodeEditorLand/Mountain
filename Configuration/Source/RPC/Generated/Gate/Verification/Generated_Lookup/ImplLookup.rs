//! # LibraryMountain::RPC::Generated::Gate::Verification::Generated_Lookup::ImplLookup: `Lookup` for the production lookup

use crate::Generated::RPC::{
	Dispatch as Dispatch_Row,
	Dispatch_Method,
	Find_Dispatch,
	Find_Gap,
	Gap,
	Gap_Known,
	Gap_Shape,
};
use crate::RPC::Dispatch as Adapter;

use super::super::super::Contract::Lookup::ContractLookup as Lookup;

impl Lookup for super::VerificationGenerated_Lookup {
	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool {
		if !Find_Dispatch(Row.Surface).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Method == Row.Method
		}) {
			return false;
		}

		if !Dispatch_Method(Row.Shape, Row.Method).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Method == Row.Method
		}) {
			return false;
		}

		matches!(
			Adapter::Resolve::Fn(Row.Surface),

			Adapter::Outcome::DispatchOutcomeEnum::Handler { Dispatch: Some(Found), .. }
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Method == Row.Method
		) && matches!(
			Adapter::Resolve_Method::Fn(Row.Shape, Row.Method),

			Adapter::Outcome::DispatchOutcomeEnum::Handler { Dispatch: Some(Found), .. }
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Method == Row.Method
		)
	}

	fn Resolves_Gap(&self, Row:&Gap) -> bool {
		if !Find_Gap(Row.Surface).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Reason == Row.Reason
		}) || !Gap_Shape(Row.Shape).is_some_and(|Found| {
			Found.Surface == Row.Surface
				&& Found.Shape == Row.Shape
				&& Found.Reason == Row.Reason
		}) || !Gap_Known(Row.Surface)
		{
			return false;
		}

		matches!(
			Adapter::Resolve::Fn(Row.Surface),

			Adapter::Outcome::DispatchOutcomeEnum::Gap(Found)
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Reason == Row.Reason
		) && matches!(
			Adapter::Resolve_Method::Fn(Row.Shape, "$missing"),

			Adapter::Outcome::DispatchOutcomeEnum::Gap(Found)
				if Found.Surface == Row.Surface
					&& Found.Shape == Row.Shape
					&& Found.Reason == Row.Reason
		)
	}
}
