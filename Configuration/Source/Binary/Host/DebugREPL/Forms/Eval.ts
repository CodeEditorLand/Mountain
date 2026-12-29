// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Eval.ts: DebugREPL eval relay script.
 *
 * @module Binary/Host/DebugREPL/Forms/Eval
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Host/DebugREPL/Forms/Eval.js`; `Eval.rs` replaces the
 *   single payload expression placeholder with the JSON
 *   object `{ __LAND_ID__, __LAND_URL__, __LAND_JS__ }`. No runtime parser or
 *   token binder is involved.
 * - Compiles the bound JS source with the async function constructor: the
 *   expression form `return (<Js>\n);` is tried first, then the body form, so
 *   expressions and statement bodies both resolve to the awaited value.
 * - Ships `{ok, value, undefined}` or `{ok:false, error}` to Rust through the
 *   CSP-safe `DebugREPLResult` relay first, then the localhost HTTP callback
 *   `POST <__LAND_URL__><id>` from that payload.
 *
 * ## Limits
 *
 * - The value must be JSON-serialisable; circular structures, BigInt and
 *   similar come back as `{ok:false, error}`.
 */

((__LAND_BIND__) => {
	var id = __LAND_BIND__.__LAND_ID__;

	var url = __LAND_BIND__.__LAND_URL__ + id;

	function fetchSend(b) {
		try {
			fetch(url, {
				body: b,
				headers: { "Content-Type": "text/plain;charset=UTF-8" },
				method: "POST",
				mode: "cors",
			}).catch(function (e) {});
		} catch (e) {}
	}

	function send(o) {
		var b;

		try {
			b = JSON.stringify(o);
		} catch (e) {
			b = JSON.stringify({
				error: "result is not JSON-serializable: " + e,
				ok: false,
			});
		}

		if (b === undefined) {
			b = JSON.stringify({ ok: true, undefined: true, value: null });
		}

		var p;

		try {
			p = JSON.parse(b);
		} catch (e) {
			p = { error: "result is not JSON-serializable", ok: false };

			b = JSON.stringify(p);
		}

		var inv = (() => {
			try {
				var T = globalThis.__TAURI_INTERNALS__;

				if (T && typeof T.invoke === "function") {
					return function (c, a) {
						return T.invoke(c, a);
					};
				}

				var H = globalThis.__LAND_HOST__;

				if (H && typeof H.Invoke === "function") {
					return function (c, a) {
						return H.Invoke(c, a);
					};
				}
			} catch (e) {}

			return null;
		})();

		if (inv) {
			try {
				Promise.resolve(
					inv("DebugREPLResult", { id: id, payload: p }),
				).then(
					function () {},

					function () {
						fetchSend(b);
					},
				);

				return;
			} catch (e) {}
		}

		fetchSend(b);
	}

	(async function () {
		try {
			((v) => {
				var u =
					v === undefined ||
					typeof v === "function" ||
					typeof v === "symbol";

				send({ ok: true, undefined: u, value: u ? null : v });
			})(
				await ((src) => {
					var AF = async function () {}.constructor;

					try {
						// An expression-form script (`(async () => { ... })();`) keeps its
						// trailing semicolon; inside `return (...)` that is a syntax error,
						// which would silently fall back to the statement body and yield
						// `undefined` (relayed as null). Trim one trailing semicolon so the
						// expression form compiles and its value is returned.
						return new AF(
							"return (" + src.replace(/;\s*$/, "") + "\n);",
						);
					} catch (e1) {
						try {
							return new AF(src);
						} catch (e2) {
							throw e2;
						}
					}
				})(__LAND_BIND__.__LAND_JS__)(),
			);
		} catch (e) {
			var m;

			try {
				m = String((e && e.stack) || e);
			} catch (_) {
				m = "unprintable exception";
			}

			send({ error: m, ok: false });
		}
	})();
})(__LAND_BIND_PAYLOAD__);
