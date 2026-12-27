// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Snapshot/Commands.ts: live renderer the workbench command registry in order.
 *
 * @module Binary/Host/DebugREPL/Forms/Snapshot/Commands
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into `OUT_DIR/Binary/Host/DebugREPL/Forms/Snapshot/Commands.js`;
 *   `Commands.rs` includes that output through `Script!` and evaluates it with `Forms::Eval::Run`.
 * - Returns the renderer facts described by the Rust contract of the form; every section
 *   is collected inside its own try/catch so a missing service yields real empty/null data.
 *
 * ## Limits
 *
 * - Point-in-time snapshot of the main window's services; no Rust-side handle or I/O.
 */
(async () => {
	var S = globalThis.__CEL_SERVICES__;

	var W = globalThis.__CEL_WORKBENCH__;

	function idsFrom(value) {
		var arr = [];

		if (!value) return arr;

		function push(x) {
			if (typeof x === "string") {
				arr.push(x);
			} else if (Array.isArray(x)) {
				arr.push(
					typeof x[0] === "string"
						? x[0]
						: String((x[0] && x[0].id) || x[0]),
				);
			} else if (x && typeof x === "object") {
				arr.push(String(x.id || x.key || x));
			}
		}

		try {
			if (Array.isArray(value)) {
				for (var i = 0; i < value.length; i++) {
					push(value[i]);
				}

				return arr;
			}

			if (typeof value.keys === "function") {
				for (var k of value.keys()) {
					arr.push(
						typeof k === "string" ? k : String((k && k.id) || k),
					);
				}

				return arr;
			}

			if (typeof value[Symbol.iterator] === "function") {
				for (var x of value) {
					push(x);
				}

				return arr;
			}

			if (typeof value === "object") {
				for (var key in value) {
					if (Object.prototype.hasOwnProperty.call(value, key)) {
						arr.push(key);
					}
				}
			}
		} catch (e) {}

		return arr;
	}

	var Reg = S && S.CommandRegistry;

	if (Reg && typeof Reg.getCommands === "function") {
		try {
			var list = await Reg.getCommands();

			var a = idsFrom(list);

			if (a.length) {
				return {
					available: true,
					commands: a,
					count: a.length,
					via: "command-registry",
				};
			}
		} catch (e) {}
	}

	if (Reg && Reg._commands) {
		try {
			var b = idsFrom(Reg._commands);

			if (b.length) {
				return {
					available: true,
					commands: b,
					count: b.length,
					via: "command-registry",
				};
			}
		} catch (e) {}
	}

	if (W && W.commands && typeof W.commands.getCommands === "function") {
		try {
			var list2 = await W.commands.getCommands(false);

			var c = idsFrom(list2);

			if (c.length) {
				return {
					available: true,
					commands: c,
					count: c.length,
					via: "workbench",
				};
			}
		} catch (e) {}
	}

	if (S && S.Commands && typeof S.Commands.getCommands === "function") {
		try {
			var list3 = await S.Commands.getCommands(false);

			var d = idsFrom(list3);

			if (d.length) {
				return {
					available: true,
					commands: d,
					count: d.length,
					via: "services",
				};
			}
		} catch (e) {}
	}

	return {
		available: false,
		reason: "no workbench command registry exposing commands (tried __CEL_SERVICES__.CommandRegistry.getCommands(), CommandRegistry._commands, __CEL_WORKBENCH__.commands.getCommands(false), __CEL_SERVICES__.Commands.getCommands(false))",
	};
})();
