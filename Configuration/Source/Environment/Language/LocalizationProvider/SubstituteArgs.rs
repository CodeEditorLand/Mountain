//! # LibraryMountain::Environment::Language::LocalizationProvider::SubstituteArgs: fn

/// Substitutes `{0}`, `{1}`, ... in `Template` with `Args` in one pass.
///
/// Only a `{` ... `}` group whose interior is entirely ASCII digits and names
/// an in-range argument is replaced; every other brace sequence (including
/// `{10}` when only two args exist) is left verbatim. Replaced argument text is
/// appended directly and never rescanned, so an argument containing `{1}` does
/// not get expanded by a later argument.
pub(crate) fn Fn(Template:&str, Args:&[String]) -> String {
	let mut Result = String::with_capacity(Template.len());

	let mut Index = 0;

	while Index < Template.len() {
		let Rest = &Template[Index..];

		let Some(Character) = Rest.chars().next() else {
			break;
		};

		if Character == '{' {
			if let Some(End) = Rest.find('}') {
				let Inner = &Rest[1..End];

				if !Inner.is_empty()
					&& Inner.bytes().all(|Byte| Byte.is_ascii_digit())
				{
					if let Ok(Position) = Inner.parse::<usize>() {
						if let Some(Argument) = Args.get(Position) {
							Result.push_str(Argument);

							Index += End + 1;

							continue;
						}
					}
				}
			}
		}

		Result.push(Character);

		Index += Character.len_utf8();
	}

	Result
}

use Common::{
	Environment::Values::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement::Trait as _,
	Localization,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use url::Url;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState;
