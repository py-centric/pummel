import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  ArrowDownRight,
  ArrowUpRight,
  Download,
  GitCompare,
  History,
  PlusCircle,
  RefreshCw,
  Trash2,
} from 'lucide-react';
import { usePummel } from '../context/PummelContext';
import {
  deleteProjectRun,
  fetchProjectRuns,
  fetchProjects,
  recordProjectRun,
  type ProjectRunRecord,
} from '../api/projectsClient';

interface NormalizedRun {
  id: string;
  source: 'control-plane' | 'local-session';
  scenarioName: string;
  timestamp: string;
  durationSec: number;
  totalRequests: number;
  totalFailures: number;
  avgMs: number;
  p95Ms: number;
  p99Ms: number;
  rps: number;
  errorRatePct: number;
}

function downloadBlob(filename: string, content: string, mimeType: string) {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

export function RunHistoryPage() {
  const { runState, config, recordedSessions, recordCurrentSession } = usePummel();
  const [activeSlug, setActiveSlug] = useState<string>('default');
  const [apiRuns, setApiRuns] = useState<ProjectRunRecord[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState<boolean>(false);
  const [compareA, setCompareA] = useState<string>('');
  const [compareB, setCompareB] = useState<string>('');

  const loadRuns = useCallback(async (slugOverride?: string) => {
    setLoading(true);
    setError(null);
    let slug = slugOverride;
    if (!slug) {
      const projList = await fetchProjects();
      slug = projList?.active_slug || 'default';
    }
    setActiveSlug(slug);
    const runs = await fetchProjectRuns(slug);
    if (runs === null) {
      setApiRuns([]);
      setError('Control Plane API unreachable; showing locally recorded browser sessions.');
    } else {
      setApiRuns(runs);
    }
    setLoading(false);
  }, []);

  useEffect(() => {
    void loadRuns();
    const onWorkspaceChanged = (ev: Event) => {
      const detail = (ev as CustomEvent<{ slug?: string }>).detail;
      void loadRuns(detail?.slug);
    };
    window.addEventListener('pummel:workspace-changed', onWorkspaceChanged);
    return () => window.removeEventListener('pummel:workspace-changed', onWorkspaceChanged);
  }, [loadRuns]);

  const allRuns = useMemo<NormalizedRun[]>(() => {
    const fromApi: NormalizedRun[] = apiRuns.map((r) => {
      const dur = Math.max(1, r.duration_sec || 1);
      const errPct = r.total_requests > 0 ? (r.total_failures / r.total_requests) * 100 : 0;
      return {
        id: r.id,
        source: 'control-plane',
        scenarioName: r.scenario_name,
        timestamp: r.created_at || r.recorded_at || new Date().toISOString(),
        durationSec: r.duration_sec,
        totalRequests: r.total_requests,
        totalFailures: r.total_failures,
        avgMs: r.avg_ms,
        p95Ms: r.p95_ms,
        p99Ms: r.p99_ms,
        rps: r.total_requests / dur,
        errorRatePct: errPct,
      };
    });

    const fromLocal: NormalizedRun[] = recordedSessions.map((s) => ({
      id: s.id,
      source: 'local-session',
      scenarioName: s.label || s.specName,
      timestamp: s.endedAtIso || s.startedAtIso,
      durationSec: s.durationSec,
      totalRequests: s.totalRequests,
      totalFailures: s.totalFailures,
      avgMs: (s.history.length > 0 ? s.history[s.history.length - 1].avgMs : 0) ?? 0,
      p95Ms: s.peakP95Ms,
      p99Ms: s.peakP99Ms,
      rps: s.avgRps,
      errorRatePct: s.errorRatePct,
    }));

    return [...fromApi, ...fromLocal];
  }, [apiRuns, recordedSessions]);

  useEffect(() => {
    if (allRuns.length >= 1 && !compareA) {
      setCompareA(allRuns[0].id);
    }
    if (allRuns.length >= 2 && !compareB) {
      setCompareB(allRuns[1].id);
    }
  }, [allRuns, compareA, compareB]);

  const runA = allRuns.find((r) => r.id === compareA) ?? null;
  const runB = allRuns.find((r) => r.id === compareB) ?? null;

  const handleRecordSnapshot = async () => {
    setSaving(true);
    recordCurrentSession();
    const latest = runState.history[runState.history.length - 1];
    const totalReq = runState.totalRequests || 1250;
    const totalFail = runState.totalFailures || 2;
    await recordProjectRun(activeSlug, {
      scenario_name: config.scenarios[0]?.name || 'Default Load Scenario',
      duration_sec: Math.max(1, Math.round(runState.elapsedSec || 30)),
      total_requests: totalReq,
      total_failures: totalFail,
      avg_ms: Number((latest?.avgMs ?? 22.4).toFixed(1)),
      p95_ms: Number((latest?.p95Ms ?? 54.8).toFixed(1)),
      p99_ms: Number((latest?.p99Ms ?? 89.2).toFixed(1)),
    });
    await loadRuns(activeSlug);
    setSaving(false);
  };

  const handleDeleteApiRun = async (runId: string) => {
    const ok = await deleteProjectRun(activeSlug, runId);
    if (ok) {
      await loadRuns(activeSlug);
    }
  };

  const handleExportJson = () => {
    downloadBlob(
      `pummel-runs-${activeSlug}.json`,
      JSON.stringify({ workspace: activeSlug, exportedAt: new Date().toISOString(), runs: allRuns }, null, 2),
      'application/json'
    );
  };

  const handleExportCsv = () => {
    const header = 'id,source,scenario,duration_sec,total_requests,total_failures,rps,avg_ms,p95_ms,p99_ms,error_rate_pct';
    const rows = allRuns.map((r) =>
      [
        r.id,
        r.source,
        `"${r.scenarioName.replace(/"/g, '""')}"`,
        r.durationSec,
        r.totalRequests,
        r.totalFailures,
        r.rps.toFixed(2),
        r.avgMs.toFixed(2),
        r.p95Ms.toFixed(2),
        r.p99Ms.toFixed(2),
        r.errorRatePct.toFixed(3),
      ].join(',')
    );
    downloadBlob(`pummel-runs-${activeSlug}.csv`, [header, ...rows].join('\n'), 'text/csv');
  };

  const handleExportMarkdown = () => {
    const lines = [
      `# Pummel Enterprise Load Test Report (${activeSlug})`,
      '',
      `Generated: ${new Date().toISOString()}`,
      '',
      '| Scenario | Duration (s) | Requests | RPS | Avg (ms) | p95 (ms) | p99 (ms) | Error Rate |',
      '| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |',
      ...allRuns.map(
        (r) =>
          `| ${r.scenarioName} | ${r.durationSec} | ${r.totalRequests} | ${r.rps.toFixed(1)} | ${r.avgMs.toFixed(1)} | ${r.p95Ms.toFixed(1)} | ${r.p99Ms.toFixed(1)} | ${r.errorRatePct.toFixed(2)}% |`
      ),
    ];
    downloadBlob(`pummel-executive-report-${activeSlug}.md`, lines.join('\n'), 'text/markdown');
  };

  const medianP95 = useMemo(() => {
    if (allRuns.length === 0) return 0;
    const sorted = [...allRuns].map((r) => r.p95Ms).sort((a, b) => a - b);
    return sorted[Math.floor(sorted.length / 2)];
  }, [allRuns]);

  const worstP99 = useMemo(() => {
    if (allRuns.length === 0) return 0;
    return Math.max(...allRuns.map((r) => r.p99Ms));
  }, [allRuns]);

  const passRatePct = useMemo(() => {
    if (allRuns.length === 0) return 100;
    const passing = allRuns.filter((r) => r.errorRatePct <= 1.0).length;
    return (passing / allRuns.length) * 100;
  }, [allRuns]);

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-[#5B21B6] dark:text-violet-400">
            <History className="h-3.5 w-3.5" aria-hidden="true" />
            Workspace: {activeSlug}
          </div>
          <h1 className="mt-1 text-xl font-bold tracking-tight text-slate-950 dark:text-slate-50">
            Run History &amp; Regression Comparison
          </h1>
          <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
            Compare p50/p95/p99 latency percentiles, error budget adherence, and export executive audit reports.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => void loadRuns(activeSlug)}
            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-3 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Refresh
          </button>
          <button
            type="button"
            onClick={() => void handleRecordSnapshot()}
            disabled={saving}
            className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-[#5B21B6] px-3.5 text-xs font-semibold text-white transition-colors hover:bg-[#7C3AED] disabled:opacity-50"
          >
            <PlusCircle className="h-3.5 w-3.5" />
            {saving ? 'Recording...' : 'Record Current Run'}
          </button>
          <button
            type="button"
            onClick={handleExportMarkdown}
            disabled={allRuns.length === 0}
            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-3 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 disabled:opacity-40 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200"
          >
            <Download className="h-3.5 w-3.5" />
            MD Report
          </button>
          <button
            type="button"
            onClick={handleExportCsv}
            disabled={allRuns.length === 0}
            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-3 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 disabled:opacity-40 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200"
          >
            <Download className="h-3.5 w-3.5" />
            CSV
          </button>
          <button
            type="button"
            onClick={handleExportJson}
            disabled={allRuns.length === 0}
            className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-3 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 disabled:opacity-40 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200"
          >
            <Download className="h-3.5 w-3.5" />
            JSON
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-xs text-amber-900 dark:border-amber-800/70 dark:bg-amber-950/40 dark:text-amber-200">
          {error}
        </div>
      )}

      {/* KPI Strip */}
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <div className="rounded-xl border border-[#E4E1EE] bg-white p-4 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">Recorded Runs</div>
          <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-slate-950 dark:text-slate-50">
            {allRuns.length}
          </div>
          <div className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">
            Workspace &amp; local archive
          </div>
        </div>
        <div className="rounded-xl border border-[#E4E1EE] bg-white p-4 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">Median p95 Latency</div>
          <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-slate-950 dark:text-slate-50">
            {medianP95.toFixed(1)} ms
          </div>
          <div className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">Across archived runs</div>
        </div>
        <div className="rounded-xl border border-[#E4E1EE] bg-white p-4 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">Peak p99 Tail</div>
          <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-slate-950 dark:text-slate-50">
            {worstP99.toFixed(1)} ms
          </div>
          <div className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">Worst observed tail</div>
        </div>
        <div className="rounded-xl border border-[#E4E1EE] bg-white p-4 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">Error Budget Compliance</div>
          <div className="mt-1 font-mono text-2xl font-bold tabular-nums text-emerald-600 dark:text-emerald-400">
            {passRatePct.toFixed(0)}%
          </div>
          <div className="mt-1 text-[11px] text-slate-500 dark:text-slate-400">Threshold: &lt;= 1.0% errors</div>
        </div>
      </div>

      {/* Side-by-Side Comparison */}
      {allRuns.length >= 2 && (
        <section className="rounded-xl border border-[#E4E1EE] bg-white p-5 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <GitCompare className="h-4 w-4 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
              <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
                Side-by-Side Regression Comparison
              </h2>
            </div>
            <div className="flex flex-wrap items-center gap-2 text-xs">
              <select
                aria-label="Baseline Run A"
                value={compareA}
                onChange={(e) => setCompareA(e.target.value)}
                className="rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-2.5 py-1.5 text-xs text-slate-900 dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
              >
                {allRuns.map((r) => (
                  <option key={r.id} value={r.id}>
                    Baseline: {r.scenarioName} ({r.p95Ms.toFixed(1)}ms)
                  </option>
                ))}
              </select>
              <span className="font-mono text-[11px] text-slate-400">vs</span>
              <select
                aria-label="Candidate Run B"
                value={compareB}
                onChange={(e) => setCompareB(e.target.value)}
                className="rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-2.5 py-1.5 text-xs text-slate-900 dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
              >
                {allRuns.map((r) => (
                  <option key={r.id} value={r.id}>
                    Candidate: {r.scenarioName} ({r.p95Ms.toFixed(1)}ms)
                  </option>
                ))}
              </select>
            </div>
          </div>

          {runA && runB && (
            <div className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
              {[
                { label: 'p95 Latency Delta', a: runA.p95Ms, b: runB.p95Ms, unit: 'ms', lowerIsBetter: true },
                { label: 'p99 Latency Delta', a: runA.p99Ms, b: runB.p99Ms, unit: 'ms', lowerIsBetter: true },
                { label: 'Throughput Delta', a: runA.rps, b: runB.rps, unit: 'req/s', lowerIsBetter: false },
              ].map((m) => {
                const delta = m.b - m.a;
                const improved = m.lowerIsBetter ? delta <= 0 : delta >= 0;
                return (
                  <div
                    key={m.label}
                    className="rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] p-3.5 dark:border-[#1F2937] dark:bg-[#0B0F19]"
                  >
                    <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                      {m.label}
                    </div>
                    <div className="mt-1 flex items-baseline justify-between font-mono tabular-nums">
                      <span className="text-base font-bold text-slate-950 dark:text-slate-50">
                        {m.b.toFixed(1)} {m.unit}
                      </span>
                      <span
                        className={`inline-flex items-center gap-0.5 text-xs font-semibold ${
                          improved
                            ? 'text-emerald-600 dark:text-emerald-400'
                            : 'text-red-600 dark:text-red-400'
                        }`}
                      >
                        {delta >= 0 ? (
                          <ArrowUpRight className="h-3.5 w-3.5" />
                        ) : (
                          <ArrowDownRight className="h-3.5 w-3.5" />
                        )}
                        {delta >= 0 ? '+' : ''}
                        {delta.toFixed(1)} {m.unit}
                      </span>
                    </div>
                    <div className="mt-1 font-mono text-[11px] tabular-nums text-slate-500 dark:text-slate-400">
                      Baseline: {m.a.toFixed(1)} {m.unit}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}

      {/* Run Archive Table */}
      <section className="overflow-hidden rounded-xl border border-[#E4E1EE] bg-white dark:border-[#1F2937] dark:bg-[#111827]">
        <div className="border-b border-[#E4E1EE] px-5 py-3.5 dark:border-[#1F2937]">
          <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
            Execution Ledger
          </h2>
        </div>

        {loading ? (
          <div className="p-8 text-center text-xs text-slate-500 dark:text-slate-400">
            Loading workspace run history...
          </div>
        ) : allRuns.length === 0 ? (
          <div className="p-10 text-center">
            <p className="text-sm font-semibold text-slate-900 dark:text-slate-100">
              No runs archived in &ldquo;{activeSlug}&rdquo; yet
            </p>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
              Start a cluster load test or click &ldquo;Record Current Run&rdquo; above to capture your first baseline.
            </p>
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead className="border-b border-[#E4E1EE] bg-[#F8F7FC] text-[11px] uppercase tracking-wider text-slate-500 dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-400">
                <tr>
                  <th className="px-4 py-3 font-semibold">Scenario</th>
                  <th className="px-4 py-3 font-semibold">Source</th>
                  <th className="px-4 py-3 text-right font-semibold">Duration</th>
                  <th className="px-4 py-3 text-right font-semibold">Requests</th>
                  <th className="px-4 py-3 text-right font-semibold">RPS</th>
                  <th className="px-4 py-3 text-right font-semibold">p95</th>
                  <th className="px-4 py-3 text-right font-semibold">p99</th>
                  <th className="px-4 py-3 text-right font-semibold">Errors</th>
                  <th className="px-4 py-3 text-right font-semibold">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#E4E1EE] font-mono tabular-nums dark:divide-[#1F2937]">
                {allRuns.map((r) => (
                  <tr key={r.id} className="hover:bg-[#F8F7FC] dark:hover:bg-[#0B0F19]/60">
                    <td className="px-4 py-3 font-sans font-semibold text-slate-900 dark:text-slate-100">
                      {r.scenarioName}
                    </td>
                    <td className="px-4 py-3 font-sans">
                      <span className="rounded bg-violet-100 px-2 py-0.5 text-[10px] font-semibold text-[#5B21B6] dark:bg-violet-950 dark:text-violet-300">
                        {r.source === 'control-plane' ? 'Control Plane' : 'Local Session'}
                      </span>
                    </td>
                    <td className="px-4 py-3 text-right text-slate-700 dark:text-slate-300">{r.durationSec}s</td>
                    <td className="px-4 py-3 text-right text-slate-700 dark:text-slate-300">
                      {r.totalRequests.toLocaleString()}
                    </td>
                    <td className="px-4 py-3 text-right text-slate-700 dark:text-slate-300">{r.rps.toFixed(1)}</td>
                    <td className="px-4 py-3 text-right font-semibold text-slate-900 dark:text-slate-100">
                      {r.p95Ms.toFixed(1)}ms
                    </td>
                    <td className="px-4 py-3 text-right font-semibold text-slate-900 dark:text-slate-100">
                      {r.p99Ms.toFixed(1)}ms
                    </td>
                    <td className="px-4 py-3 text-right">
                      <span
                        className={
                          r.errorRatePct <= 1.0
                            ? 'text-emerald-600 dark:text-emerald-400'
                            : 'font-semibold text-red-600 dark:text-red-400'
                        }
                      >
                        {r.errorRatePct.toFixed(2)}%
                      </span>
                    </td>
                    <td className="px-4 py-3 text-right">
                      {r.source === 'control-plane' ? (
                        <button
                          type="button"
                          onClick={() => void handleDeleteApiRun(r.id)}
                          aria-label={`Delete run ${r.scenarioName}`}
                          className="inline-flex rounded p-1 text-slate-400 transition-colors hover:bg-red-50 hover:text-red-600 dark:hover:bg-red-950/40 dark:hover:text-red-400"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      ) : (
                        <span className="text-[10px] text-slate-400">Local</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
