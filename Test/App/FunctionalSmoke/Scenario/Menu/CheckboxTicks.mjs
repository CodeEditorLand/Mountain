/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Menu/CheckboxTicks.mjs: Scenario body for menu.checkbox-ticks: Menu checkboxes draw exactly one visible .menu-item-check tick only when checked (none on plain/unchecked items).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Menu/CheckboxTicks
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import menuDump from "../../Helper/Input/MenuDump.mjs";
import openMenu from "../../Helper/Input/OpenMenu.mjs";
import visibleMenuState from "../../Helper/Input/VisibleMenuState.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";

export default async () => {
	await ensureQuickClosed();
	const evaluateTicks = (items, menuName) => {
		const checkboxes = items.filter(
			(i) => i.role === "menuitemcheckbox",
		);
		const plain = items.filter((i) => i.role === "menuitem");
		const offenders = [];
		for (const i of checkboxes) {
			const expected = i.ariaChecked === "true" ? 1 : 0;
			if (i.visibleTicks !== expected)
				offenders.push({
					ariaChecked: i.ariaChecked,
					checkedClass: i.checkedClass,
					expectedTicks: expected,
					label: i.label,
					role: i.role,
					tickElementCount: i.tickElementCount,
					visibleTicks: i.visibleTicks,
				});
		}
		for (const i of plain) {
			if (i.visibleTicks !== 0)
				offenders.push({
					ariaChecked: i.ariaChecked,
					checkedClass: i.checkedClass,
					expectedTicks: 0,
					label: i.label,
					role: i.role,
					tickElementCount: i.tickElementCount,
					visibleTicks: i.visibleTicks,
				});
		}
		return { checkboxes, menu: menuName, offenders, plain };
	};
	const readView = async () => {
		if (
			!(await openMenu("View", [
				"Word Wrap",
				"Command Palette...",
				"Explorer",
			]))
		) {
			return {
				closed: (await ensureMenusClosed()).closed === true,
				items: [],
				itemsPollOk: false,
				opened: false,
				wordWrap: null,
			};
		}
		const itemsPoll = await poll(
			async () => (await menuDump()) || [],
			(items) =>
				items.length >= 8 &&
				items.some((i) => i.role === "menuitemcheckbox"),
			2500,
			150,
		);
		const items = itemsPoll.value || [];
		const wordWrap =
			items.find(
				(i) =>
					i.role === "menuitemcheckbox" &&
					/Word Wrap/i.test(i.label),
			) || null;
		const beforeClose = await visibleMenuState();
		const closed = await ensureMenusClosed();
		return {
			beforeClose,
			closeDetail: closed,
			closed:
				closed.closed === true &&
				(
					await poll(
						async () => visibleMenuState(),
						(st) => st.visibleCount === 0,
						2000,
						150,
					)
				).ok,
			items,
			itemsPollOk: itemsPoll.ok,
			opened: true,
			wordWrap,
		};
	};
	const toggleWordWrap = async () => {
		if (
			!(await openMenu("View", [
				"Word Wrap",
				"Command Palette...",
				"Explorer",
			]))
		) {
			await ensureMenusClosed();
			return {
				ok: false,
				reason: "View menu did not open for toggle",
			};
		}
		// Let the opened menu finish layout before measuring the item center.
		await sleep(450);
		const rect = await cdp.evalFn((label) => {
			const isVisible = (m) => {
				const b = m.getBoundingClientRect();
				const cs = getComputedStyle(m);
				return (
					b.width > 0 &&
					b.height > 0 &&
					cs.display !== "none" &&
					cs.visibility !== "hidden" &&
					Number(cs.opacity) !== 0
				);
			};
			const menu = [...document.querySelectorAll(".monaco-menu")]
				.filter(isVisible)
				.sort(
					(a, b) =>
						b.querySelectorAll(".action-item").length -
						a.querySelectorAll(".action-item").length,
				)[0];
			if (!menu) return null;
			const it = [...menu.querySelectorAll(".action-item")].find(
				(x) =>
					(
						x.querySelector(".action-label")?.textContent || ""
					).trim() === label,
			);
			if (!it) return null;
			const b = (
				it.querySelector("a.action-menu-item") || it
			).getBoundingClientRect();
			if (b.width < 2 || b.height < 2) return null;
			return {
				label,
				x: Math.round(b.left + b.width / 2),
				y: Math.round(b.top + b.height / 2),
			};
		}, "Word Wrap");
		if (!rect) {
			await ensureMenusClosed();
			return { ok: false, reason: "Word Wrap item rect not found" };
		}
		// Human-timed press/release: a zero-delay clickAt only focuses the item and leaves the menu open.
		await cdp.send("Input.dispatchMouseEvent", {
			type: "mouseMoved",
			x: rect.x,
			y: rect.y,
		});
		await sleep(80);
		await cdp.send("Input.dispatchMouseEvent", {
			button: "left",
			clickCount: 1,
			type: "mousePressed",
			x: rect.x,
			y: rect.y,
		});
		await sleep(90);
		await cdp.send("Input.dispatchMouseEvent", {
			button: "left",
			clickCount: 1,
			type: "mouseReleased",
			x: rect.x,
			y: rect.y,
		});
		await sleep(450);
		const closedAfterClick = await poll(
			async () => visibleMenuState(),
			(st) => st.visibleCount === 0,
			2000,
			120,
		);
		const closed = await ensureMenusClosed();
		return {
			clicked: rect,
			closedAfterClick: closedAfterClick.ok,
			closedDetail: closed,
			ok: closedAfterClick.ok && closed.closed === true,
		};
	};
	const isChecked = (state) =>
		!!(state.wordWrap && state.wordWrap.ariaChecked === "true");
	const setWordWrap = async (target) => {
		const attempts = [];
		for (let i = 0; i < 3; i++) {
			const before = await readView();
			if (!before.opened || !before.wordWrap) {
				attempts.push({
					error: "cannot read Word Wrap state",
					opened: before.opened,
					wordWrap: before.wordWrap,
				});
				continue;
			}
			if (isChecked(before) === target)
				return {
					attempts,
					before: before.wordWrap,
					final: before.wordWrap,
					ok: true,
				};
			const viaMenu = await toggleWordWrap();
			await sleep(350);
			let after = await readView();
			if (isChecked(after) === target) {
				attempts.push({
					after: after.wordWrap?.ariaChecked ?? null,
					before: before.wordWrap.ariaChecked,
					clicked: viaMenu.clicked,
					via: "menu-click",
				});
				return {
					attempts,
					before: before.wordWrap,
					final: after.wordWrap,
					ok: true,
				};
			}
			// Fallback only if the real menu click did not flip the state.
			let commandReply = null;
			try {
				commandReply = await repl.ui(
					"editor.action.toggleWordWrap",
					undefined,
					8000,
				);
			} catch (e) {
				commandReply = { error: String(e.message || e), ok: false };
			}
			await sleep(500);
			after = await readView();
			attempts.push({
				after: after.wordWrap?.ariaChecked ?? null,
				before: before.wordWrap.ariaChecked,
				commandReply,
				menuToggle: viaMenu,
				via: "menu-click+command-fallback",
			});
			if (isChecked(after) === target)
				return {
					attempts,
					before: before.wordWrap,
					final: after.wordWrap,
					ok: true,
				};
		}
		return { attempts, final: (await readView()).wordWrap, ok: false };
	};
	// Baseline follows the ACTIVE editor's effective wrapping, not only the global default:
	// language-specific configurationDefaults (e.g. [markdown] editor.wordWrap = "on") make the
	// View > Word Wrap checkbox correctly checked while Configuration.getValue('editor.wordWrap') is "off".
	const effectiveBefore = await (async () => {
		try {
			return await repl.evalFn(() => {
				try {
					const S = globalThis.__CEL_SERVICES__ || {};
					const out = {
						config: null,
						contextKey: null,
						languageID: null,
						rawWordWrap: null,
						wrappingColumn: null,
					};
					try {
						out.config =
							S.Configuration &&
							typeof S.Configuration.getValue === "function"
								? S.Configuration.getValue(
										"editor.wordWrap",
									)
								: null;
					} catch (e) {}
					try {
						const ed =
							S.EditorService &&
							S.EditorService.activeTextEditorControl;
						if (ed) {
							if (typeof ed.getRawOptions === "function") {
								const raw = ed.getRawOptions() || {};
								out.rawWordWrap = raw.wordWrap ?? null;
								out.wrappingColumn =
									raw.wrappingColumn ?? null;
							}
							const model = ed.getModel && ed.getModel();
							if (
								model &&
								typeof model.getLanguageId === "function"
							)
								out.languageID = model.getLanguageId();
						}
					} catch (e) {}
					try {
						const ck = S.ContextKey;
						if (ck) {
							if (typeof ck.getContextKeyValue === "function")
								out.contextKey =
									ck.getContextKeyValue("editorWordWrap");
							else if (typeof ck.getValue === "function")
								out.contextKey =
									ck.getValue("editorWordWrap");
							else if (typeof ck.getContext === "function")
								out.contextKey =
									ck.getContext("editorWordWrap");
						}
					} catch (e) {}
					return out;
				} catch (e) {
					return { error: String((e && e.message) || e) };
				}
			});
		} catch (e) {
			return { error: String((e && e.message) || e) };
		}
	})();
	const configBefore =
		effectiveBefore && effectiveBefore.config !== undefined
			? effectiveBefore.config
			: null;
	const effectiveWrap = (() => {
		if (!effectiveBefore || effectiveBefore.error) return null;
		if (typeof effectiveBefore.contextKey === "boolean")
			return effectiveBefore.contextKey;
		if (effectiveBefore.rawWordWrap === "on") return true;
		if (effectiveBefore.rawWordWrap === "off") return false;
		if (typeof effectiveBefore.wrappingColumn === "number")
			return effectiveBefore.wrappingColumn !== -1;
		return null;
	})();
	const initial = await readView();
	if (!initial.opened || !initial.wordWrap)
		return {
			dependsOn: ["View menu Word Wrap checkbox rendered"],
			evidence: {
				configBefore,
				effectiveBefore,
				initial,
				stage: "initial-read",
			},
			owner: "menus / workbench CSS",
			pass: false,
		};
	const originalChecked = isChecked(initial);
	// Baseline = the active editor's effective wrapping when readable; otherwise the global explicit config.
	const baseline =
		typeof effectiveWrap === "boolean"
			? effectiveWrap
			: configBefore === "on"
				? true
				: configBefore === "off"
					? false
					: originalChecked;
	let normalizedBefore = null;
	if (originalChecked !== baseline)
		normalizedBefore = await setWordWrap(baseline);
	// State A: baseline.
	const stateA = await readView();
	const evalA = evaluateTicks(stateA.items, "View");
	// State B: opposite state via a real menu click on Word Wrap.
	const toB = await setWordWrap(!baseline);
	const stateB = await readView();
	const evalB = evaluateTicks(stateB.items, "View");
	// Restore baseline (Word Wrap's original intended state) and verify both menu state and tick counts.
	const restore = await setWordWrap(baseline);
	const stateFinal = await readView();
	const evalFinal = evaluateTicks(stateFinal.items, "View");
	let configAfter = null;
	try {
		configAfter = await repl.evalFn(() => {
			try {
				return globalThis.__CEL_SERVICES__.Configuration.getValue(
					"editor.wordWrap",
				);
			} catch (e) {
				return "ERR:" + e.message;
			}
		});
	} catch {
		/* ignore */
	}
	const pass =
		stateA.opened &&
		stateA.itemsPollOk &&
		stateA.closed &&
		evalA.checkboxes.length >= 1 &&
		evalA.offenders.length === 0 &&
		isChecked(stateA) === baseline &&
		toB.ok &&
		stateB.opened &&
		stateB.itemsPollOk &&
		stateB.closed &&
		isChecked(stateB) === !baseline &&
		evalB.offenders.length === 0 &&
		restore.ok &&
		stateFinal.opened &&
		stateFinal.itemsPollOk &&
		stateFinal.closed &&
		isChecked(stateFinal) === baseline &&
		evalFinal.offenders.length === 0 &&
		(!normalizedBefore || normalizedBefore.ok);
	const slim = (ev, st) => ({
		ariaChecked: st.wordWrap?.ariaChecked ?? null,
		checkedClass: st.wordWrap?.checkedClass ?? null,
		offenders: ev.offenders.slice(0, 8),
		plainItems: ev.plain.length,
		plainItemsWithVisibleTick: ev.plain.filter(
			(i) => i.visibleTicks > 0,
		).length,
		tickClasses: st.wordWrap?.tickClasses ?? null,
		tickElementCount: st.wordWrap?.tickElementCount ?? null,
		visibleTicks: st.wordWrap?.visibleTicks ?? null,
	});
	return {
		dependsOn: [
			"workbench menu checkbox rendering/CSS",
			"View menu Word Wrap checkbox toggles via real menu click",
		],
		evidence: {
			baselineChecked: baseline,
			baselineSource:
				typeof effectiveWrap === "boolean"
					? "active-editor-effective-wrapping"
					: "global-configuration",
			baselineState: {
				...slim(evalA, stateA),
				closed: stateA.closed,
			},
			configAfter,
			configBefore,
			effectiveBaseline: effectiveWrap,
			effectiveBefore,
			menu: "View",
			normalizedBefore: normalizedBefore
				? {
						from: normalizedBefore.before?.ariaChecked ?? null,
						ok: normalizedBefore.ok,
						to: normalizedBefore.final?.ariaChecked ?? null,
					}
				: null,
			originalMenuChecked: originalChecked,
			restore: {
				closed: stateFinal.closed,
				finalAriaChecked: stateFinal.wordWrap?.ariaChecked ?? null,
				finalCheckedClass:
					stateFinal.wordWrap?.checkedClass ?? null,
				finalVisibleTicks:
					stateFinal.wordWrap?.visibleTicks ?? null,
				offenders: evalFinal.offenders.slice(0, 8),
				ok: restore.ok,
			},
			sampleItems: stateA.items.slice(0, 4).map((i) => ({
				ariaChecked: i.ariaChecked,
				checkedClass: i.checkedClass,
				label: i.label,
				role: i.role,
				tickElementCount: i.tickElementCount,
				visibleTicks: i.visibleTicks,
			})),
			tickCountingRule:
				'only .menu-item-check spans inside each .action-item are counted; the item own checked class on <a class="action-menu-item checked"> is state, not a tick',
			toggleAttempts: {
				restore: restore.attempts,
				toOpposite: toB.attempts,
			},
			toggledState: {
				expectedChecked: !baseline,
				toggleOk: toB.ok,
				...slim(evalB, stateB),
				closed: stateB.closed,
			},
		},
		owner: "menus / workbench CSS",
		pass,
	};
};
