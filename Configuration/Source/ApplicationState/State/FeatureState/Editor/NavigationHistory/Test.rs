//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test: unit tests

#[cfg(test)]
mod AssertInvariant;

#[cfg(test)]
mod RoundTrip;

#[cfg(test)]
mod PushTruncatesForwardTail;

#[cfg(test)]
mod Clear;

#[cfg(test)]
mod CloneSharesHistory;
