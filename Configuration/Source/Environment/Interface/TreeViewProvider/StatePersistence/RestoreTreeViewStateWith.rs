//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::RestoreTreeViewStateWith: restore fields
//!
//! ## Contract
//!
//! - `Fn(&TreeViewsState, <ViewIdentifier>, <StateValue>, Emit) -> Result<(),
//!   Error_Common::Enum>`: applies persisted `Title`, `Description`, `Message`,
//!   `Badge`, `CanSelectMany`, `HasHandleDrag`, `HasHandleDrop`, `IsVisible`,
//!   `ExpandedNodes` and `SelectedHandles` under the map update guard, then
//!   emits `TreeViewRestoreState` with `{state, viewId}` after dropping the
//!   guard.
//! - `MUST NOT` hold the `ActiveTreeViews` guard across the emit; a listener
//!   may re-read the map (covered by the re-entrancy test).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism:
//!   `Option`/`match` on the `update` result), and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! - With `ReactorSurfaceState`, `Fn` takes `&TreeViews::SurfaceTreeViews`, is
//!   `async`, and applies the same persisted fields through the tree views
//!   reactor's typed `Update` command. The emit still runs only after the actor
//!   has replied and published the new snapshot, so no guard is held across it.
//! - Without `ReactorSurfaceState`, the default-mode signature and body are
//!   unchanged.
//!
//! ## Limits
//!
//! - Restores the view-level fields and per-item expansion/selection listed
//!   above only; tree item children/handles, scroll position, column widths,
//!   sorting and provider-specific state are neither saved nor applied.
//! - `Badge` is restored through `SetBadge` (capped at 2,048 bytes); a longer
//!   persisted badge is skipped and the failure is logged.

/// Applies the persisted fields to the named view, then emits
/// `TreeViewRestoreState`.
#[cfg(not(feature = "ReactorSurfaceState"))]
pub(crate) fn Fn<F>(
	TreeViews: &TreeViewsState,

	ViewIdentifier: &str,

	StateValue: &Value,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload: Option<Value> =
		TreeViews.update(ViewIdentifier, |_, ViewState| {
			match M!(StateValue |> Key("Title") |> Texted) {
				Some(Title) => {
					ViewState.Title = Some(Title.to_string());
				},

				None => {},
			}

			match M!(StateValue |> Key("Description") |> Texted) {
				Some(Description) => {
					ViewState.Description = Some(Description.to_string());
				},

				None => {},
			}

			match M!(StateValue |> Key("Message") |> Texted) {
				Some(Message) => {
					match ViewState.SetMessage(Message.to_string()) {
						Ok(()) => {},

						Err(Error) => {
							dev_log!(
								"extensions",
								"warn: [TreeViewProvider] persisted message for '{}' \
								skipped: {}",
								ViewIdentifier,
								Error
							);
						},
					}
				},

				None => {},
			}

			match M!(StateValue |> Key("Badge") |> Texted) {
				Some(Badge) => {
					match ViewState.SetBadge(Badge.to_string()) {
						Ok(()) => {},

						Err(Error) => {
							dev_log!(
								"extensions",
								"warn: [TreeViewProvider] persisted badge for '{}' \
								skipped: {}",
								ViewIdentifier,
								Error
							);
						},
					}
				},

				None => {},
			}

			if let Some(CanSelectMany) =
				StateValue.get("CanSelectMany").and_then(Value::as_bool)
			{
				ViewState.CanSelectMany = CanSelectMany;
			}

			if let Some(HasHandleDrag) =
				StateValue.get("HasHandleDrag").and_then(Value::as_bool)
			{
				ViewState.HasHandleDrag = HasHandleDrag;
			}

			if let Some(HasHandleDrop) =
				StateValue.get("HasHandleDrop").and_then(Value::as_bool)
			{
				ViewState.HasHandleDrop = HasHandleDrop;
			}

			if let Some(IsVisible) =
				StateValue.get("IsVisible").and_then(Value::as_bool)
			{
				ViewState.IsVisible = IsVisible;
			}

			if let Some(Expanded) =
				StateValue.get("ExpandedNodes").and_then(Value::as_object)
			{
				for (Handle, Flag) in Expanded {
					if let Some(FlagValue) = Flag.as_bool() {
						ViewState.SetExpanded(Handle, FlagValue);
					}
				}
			}

			if let Some(Selected) =
				StateValue.get("SelectedHandles").and_then(Value::as_array)
			{
				ViewState.SetSelection(
					Selected
						.iter()
						.filter_map(Value::as_str)
						.map(str::to_string)
						.collect(),
				);
			}

			// View-level fields and per-item expansion/selection above are
			// restored; tree item children/handles are not.
			json!({
				"state": StateValue,
				"viewId": ViewIdentifier,
			})
		});

	match Payload {
		Some(Payload) => {
			Emit(SkyEvent::Enum::TreeViewRestoreState.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				},
			)
		},

		None => {
			Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
				ViewIdentifier: ViewIdentifier.to_string(),
			})
		},
	}
}

/// Applies the persisted fields to the named view through the owning reactor,
/// then emits `TreeViewRestoreState` after the actor has published the new
/// snapshot.
#[cfg(feature = "ReactorSurfaceState")]
pub(crate) async fn Fn<F>(
	TreeViews: &TreeViews,

	ViewIdentifier: &str,

	StateValue: &Value,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let StateValueForUpdate = StateValue.clone();

	let ViewIdentifierForUpdate = ViewIdentifier.to_string();

	let Found = TreeViews
		.Update(ViewIdentifier, move |_, ViewState| {
			match M!(StateValueForUpdate |> Key("Title") |> Texted) {
				Some(Title) => {
					ViewState.Title = Some(Title.to_string());
				},

				None => {},
			}

			match M!(StateValueForUpdate |> Key("Description") |> Texted) {
				Some(Description) => {
					ViewState.Description = Some(Description.to_string());
				},

				None => {},
			}

			match M!(StateValueForUpdate |> Key("Message") |> Texted) {
				Some(Message) => {
					match ViewState.SetMessage(Message.to_string()) {
						Ok(()) => {},

						Err(Error) => {
							dev_log!(
								"extensions",
								"warn: [TreeViewProvider] persisted message for '{}' \
								skipped: {}",
								ViewIdentifierForUpdate,
								Error
							);
						},
					}
				},

				None => {},
			}

			match M!(StateValueForUpdate |> Key("Badge") |> Texted) {
				Some(Badge) => {
					match ViewState.SetBadge(Badge.to_string()) {
						Ok(()) => {},

						Err(Error) => {
							dev_log!(
								"extensions",
								"warn: [TreeViewProvider] persisted badge for '{}' \
								skipped: {}",
								ViewIdentifierForUpdate,
								Error
							);
						},
					}
				},

				None => {},
			}

			if let Some(CanSelectMany) = StateValueForUpdate
				.get("CanSelectMany")
				.and_then(Value::as_bool)
			{
				ViewState.CanSelectMany = CanSelectMany;
			}

			if let Some(HasHandleDrag) = StateValueForUpdate
				.get("HasHandleDrag")
				.and_then(Value::as_bool)
			{
				ViewState.HasHandleDrag = HasHandleDrag;
			}

			if let Some(HasHandleDrop) = StateValueForUpdate
				.get("HasHandleDrop")
				.and_then(Value::as_bool)
			{
				ViewState.HasHandleDrop = HasHandleDrop;
			}

			if let Some(IsVisible) =
				StateValueForUpdate.get("IsVisible").and_then(Value::as_bool)
			{
				ViewState.IsVisible = IsVisible;
			}

			if let Some(Expanded) = StateValueForUpdate
				.get("ExpandedNodes")
				.and_then(Value::as_object)
			{
				for (Handle, Flag) in Expanded {
					if let Some(FlagValue) = Flag.as_bool() {
						ViewState.SetExpanded(Handle, FlagValue);
					}
				}
			}

			if let Some(Selected) = StateValueForUpdate
				.get("SelectedHandles")
				.and_then(Value::as_array)
			{
				ViewState.SetSelection(
					Selected
						.iter()
						.filter_map(Value::as_str)
						.map(str::to_string)
						.collect(),
				);
			}

			// View-level fields and per-item expansion/selection above are
			// restored; tree item children/handles are not.
		})
		.await;

	match {
		let Eliminated: Option<Value> = Found.then(|| {
			json!({
				"state": StateValue,
				"viewId": ViewIdentifier,
			})
		});

		Eliminated
	} {
		Some(Payload) => {
			Emit(SkyEvent::Enum::TreeViewRestoreState.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				},
			)
		},

		None => {
			Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
				ViewIdentifier: ViewIdentifier.to_string(),
			})
		},
	}
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};

#[cfg(not(feature = "ReactorSurfaceState"))]
use super::TreeViewsState::StatePersistenceTreeViewsState as TreeViewsState;
#[cfg(feature = "ReactorSurfaceState")]
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViews;
use crate::dev_log;
