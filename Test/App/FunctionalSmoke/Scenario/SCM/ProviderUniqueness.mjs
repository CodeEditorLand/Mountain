/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/SCM/ProviderUniqueness.mjs: Scenario body for scm.provider-uniqueness: SCM exposes exactly one git provider with unique handles and stable registration across settle and sky:replay-events.
 *
 * @module Test/App/FunctionalSmoke/Scenario/SCM/ProviderUniqueness
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import runGit from "../../Helper/Process/RunGit.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSCMServiceState from "../../Page/SCM/SCMServiceState.mjs";
import S from "../../State/Session.mjs";
import opts from "../../Value/Options.mjs";

export default async () => {
	if (!S.scratchDir) throw new Error("scratch dir unknown");
	const gitVersion = runGit(["--version"]);
	if (gitVersion.status !== 0)
		return opts.conformance
			? {
					evidence: { gitVersion },
					note:
						"git executable unavailable (conformance FAIL): " +
						(gitVersion.stderr || gitVersion.status),
					pass: false,
				}
			: {
					note:
						"git executable unavailable: " +
						(gitVersion.stderr || gitVersion.status),
					skip: true,
				};
	const rootCheck = runGit(["rev-parse", "--show-toplevel"]);
	if (rootCheck.status !== 0)
		return opts.conformance
			? {
					evidence: { rootCheck },
					note:
						"scratch workspace is not a git repository (conformance FAIL): " +
						rootCheck.stderr,
					pass: false,
				}
			: {
					note:
						"scratch workspace is not a git repository: " +
						rootCheck.stderr,
					skip: true,
				};
	await repl.ui("workbench.view.scm", undefined, 12000);
	const first =
		(
			await poll(
				async () => repl.evalFn(pfSCMServiceState),
				(s) =>
					s.servicePresent &&
					s.repositoryCount > 0 &&
					s.providerCount !== null &&
					s.providerCount > 0,
				15000,
				500,
			)
		).value || (await repl.evalFn(pfSCMServiceState));
	const distinct = (arr) => [
		...new Set(
			(arr || []).filter(
				(v) => v !== null && v !== undefined && v !== "",
			),
		),
	];
	const ids = distinct(first.providerIDs);
	const roots = distinct(
		(first.rootUris || []).map((u) => String(u).toLowerCase()),
	);
	const handleKeys = first.handleKeys || [];
	const problems = [];
	if (!first.servicePresent) problems.push("scmServiceMissing");
	if (!(first.repositoryCount === 1))
		problems.push(
			`repositoryCount=${first.repositoryCount}(expected 1)`,
		);
	if (!(first.providerCount === 1))
		problems.push(`providerCount=${first.providerCount}(expected 1)`);
	if (!(first.contextProviderCount === 1))
		problems.push(
			`scm.providerCountContext=${first.contextProviderCount}(expected 1)`,
		);
	if (!(ids.length === 1))
		problems.push(
			`distinctProviderIDs=${ids.length}(${ids.join(",")})`,
		);
	if (!(roots.length === 1))
		problems.push(
			`distinctRootURIs=${roots.length}(${roots.join(",")})`,
		);
	if (!(first.providerIDs || []).every((id) => id !== null))
		problems.push("providerIDMissing");
	if (!(first.rootUris || []).every((u) => u))
		problems.push("providerRootURIMissing");
	if (new Set(handleKeys).size !== handleKeys.length)
		problems.push(`duplicateSCMHandleKeys=${handleKeys.join(",")}`);
	if (handleKeys.some((k) => !/^scm\d+$/i.test(k)))
		problems.push(`invalidSCMHandleKey=${handleKeys.join(",")}`);
	const identity = (s) =>
		JSON.stringify({
			contextProviderCount: s.contextProviderCount,
			handleKeys: [...(s.handleKeys || [])].sort(),
			handles: s.handles,
			providerCount: s.providerCount,
			providerIDs: s.providerIDs,
			repositoryCount: s.repositoryCount,
			rootUris: s.rootUris,
		});
	await sleep(1500);
	const second = await repl.evalFn(pfSCMServiceState);
	if (identity(second) !== identity(first))
		problems.push("providerStateChangedAcrossSettle");
	const replay = await (async () => {
		try {
			const r = await repl.call("sky:replay-events", [], 20000);
			if (!r.ok) return { error: r.error, ok: false };
			let v = r.value;
			if (typeof v === "string") {
				try {
					v = JSON.parse(v);
				} catch {
					/* keep string */
				}
			}
			const pick = (key) =>
				v?.[key] ?? v?.summary?.[key] ?? v?.result?.[key] ?? NaN;
			const scmProviders = Number(pick("scmProviders"));
			const scmGroups = Number(pick("scmGroups"));
			return {
				ok: true,
				raw: v,
				scmGroups: Number.isFinite(scmGroups) ? scmGroups : null,
				scmProviders: Number.isFinite(scmProviders)
					? scmProviders
					: null,
			};
		} catch (e) {
			return { error: String(e?.message || e), ok: false };
		}
	})();
	if (!replay.ok)
		problems.push(
			`replayEventsFailed:${String(replay.error).slice(0, 120)}`,
		);
	else if (replay.scmProviders !== 0)
		problems.push(
			`replaySCMProviders=${replay.scmProviders}(expected 0; stock MainThreadSCM owns providers)`,
		);
	await sleep(1500);
	const third = await repl.evalFn(pfSCMServiceState);
	if (identity(third) !== identity(first))
		problems.push("providerStateChangedAcrossReplay");
	// DOM provider rows and registered handle ids must agree with the service.
	const domHandles = await cdp.evalFn(() => {
		const ids = [...document.querySelectorAll(".scm-view [id]")]
			.map((element) => element.id)
			.filter((id) => /^scm\d+$/i.test(id));
		return {
			ids,
			providerRows: document.querySelectorAll(
				".scm-view .scm-provider",
			).length,
		};
	});
	const orphanDomHandles = domHandles.ids.filter(
		(id) => !handleKeys.includes(id),
	);
	if (orphanDomHandles.length)
		problems.push(`orphanDomSCMHandles=${orphanDomHandles.join(",")}`);
	if (new Set(domHandles.ids).size !== domHandles.ids.length)
		problems.push(`duplicateDomSCMHandles=${domHandles.ids.join(",")}`);
	if (domHandles.providerRows !== ids.length)
		problems.push(
			`scmProviderRows=${domHandles.providerRows}(expected ${ids.length})`,
		);
	return {
		dependsOn: [
			"SCM service registration (stock MainThreadSCM + git extension provider); Mountain keeps zero SCM replay providers",
		],
		evidence: {
			distinctProviderIDs: ids,
			distinctRootUris: roots,
			domHandles,
			first,
			handleKeys,
			problems,
			replay,
			second,
			third,
		},
		owner: "SCM service / git provider registration",
		pass: problems.length === 0,
	};
};
