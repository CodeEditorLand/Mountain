//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::RestoreTreeViewStateWith: restore fields
//!
//! ## Contract
//!
//! - `Fn(&TreeViewsState::Type, <ViewIdentifier>, <StateValue>, Emit) ->
//!   Result<(),
//!   Error_Common::Enum>`: applies persisted `Title`, `Description`, `Message`,
//!   `Badge`, `CanSelectMany`, `HasHandleDrag`, `HasHandleDrop` and `IsVisible`
//!   under the map update guard, then emits `TreeViewRestoreState` with
//!   `{state, viewId}` after dropping the guard.
//! - `MUST NOT` hold the `ActiveTreeViews` guard across the emit; a listener
//!   may re-read the map (covered by the re-entrancy test).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism:
//!   `Option`/`match` on the `update` result), and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Restores the view-level fields listed above only; per-item expansion,
//!   selection, scroll position, column widths, sorting and provider-specific
//!   state are neither saved nor applied.
//! - `Badge` is restored through `SetBadge` (capped at 2,048 bytes); a longer
//!   persisted badge is skipped and the failure is logged.

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};

use super::TreeViewsState::Type as TreeViewsState;
use crate::dev_log;

/// Applies the persisted fields to the named view, then emits
/// `TreeViewRestoreState`.
pub(crate) fn Fn<F>(
	TreeViews:&TreeViewsState,

	ViewIdentifier:&str,

	StateValue:&Value,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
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

			// View-level fields above are restored; per-item tree state is not.
			json!({
				"state": StateValue,
				"viewId": ViewIdentifier,
			})
		});

	match Payload {
		Some(Payload) => {
			Emit(SkyEvent::Enum::TreeViewRestoreState.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
					}
				},
			)
		},

		None => {
			Err(Error_Common::Enum::TreeViewProviderNotFound {
				ViewIdentifier:ViewIdentifier.to_string(),
			})
		},
	}
}
