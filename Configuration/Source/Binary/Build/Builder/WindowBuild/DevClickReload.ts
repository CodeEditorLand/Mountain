// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/WindowBuild/DevClickReload.ts: dev-server blank-page reload retry.
 *
 * @module Binary/Build/WindowBuild/DevClickReload
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/WindowBuild/DevClickReload.js`; `WindowBuild.rs`
 *   includes that output as an `initialization_script` in debug builds when
 *   `LandDevURL` is set.
 * - If the workbench never mounted, the first click or key press reloads the
 *   page once (debounced at 2 s) so a navigation that beat the dev server
 *   recovers.
 *
 * ## Limits
 *
 * - Does nothing once `.monaco-workbench` exists.
 */

(function() {
	if (window.__LAND_DEV_CLICK_LOAD__) { return; }

	window.__LAND_DEV_CLICK_LOAD__ = true;

	var Last = 0;

	var Retry = function() {
		try {
			if (document.querySelector(".monaco-workbench")) { return; }

			var Now = Date.now();

			if (Now - Last < 2000) { return; }

			Last = Now;

			window.location.reload();
		} catch (e) {}
	};

	document.addEventListener("pointerdown", Retry, true);

	document.addEventListener("keydown", Retry, true);
})();
