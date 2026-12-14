import React, { useCallback, useEffect, useState } from 'react';
import {
  Activity,
  CheckCircle2,
  Moon,
  RefreshCw,
  Settings,
  ShieldCheck,
  Sliders,
  Sun,
} from 'lucide-react';
import { useTheme } from '../context/ThemeContext';
import { usePummel } from '../context/PummelContext';
import {
  fetchControlPlaneHealth,
  getStoredOperatorRole,
  getStoredOperatorToken,
  setStoredOperatorRole,
  setStoredOperatorToken,
  type ControlPlaneHealth,
} from '../api/projectsClient';

export function SettingsPage() {
  const { theme, setTheme } = useTheme();
  const { anomalyConfig, updateAnomalyConfig } = usePummel();

  const [health, setHealth] = useState<ControlPlaneHealth | null>(null);
  const [probing, setProbing] = useState(false);
  const [role, setRole] = useState(() => getStoredOperatorRole());
  const [token, setToken] = useState(() => getStoredOperatorToken());
  const [savedNotice, setSavedNotice] = useState(false);

  const probeHealth = useCallback(async () => {
    setProbing(true);
    const res = await fetchControlPlaneHealth();
    setHealth(res);
    setProbing(false);
  }, []);

  useEffect(() => {
    void probeHealth();
  }, [probeHealth]);

  const handleSaveAuth = (e: React.FormEvent) => {
    e.preventDefault();
    setStoredOperatorRole(role);
    setStoredOperatorToken(token);
    setSavedNotice(true);
    window.setTimeout(() => setSavedNotice(false), 2200);
  };

  return (
    <div className="space-y-6">
      <div>
        <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-[#5B21B6] dark:text-violet-400">
          <Settings className="h-3.5 w-3.5" aria-hidden="true" />
          Administration
        </div>
        <h1 className="mt-1 text-xl font-bold tracking-tight text-slate-950 dark:text-slate-50">
          Enterprise Settings &amp; Control Plane Diagnostics
        </h1>
        <p className="mt-1 text-xs text-slate-600 dark:text-slate-400">
          Configure appearance, anomaly detection thresholds, RBAC session identity, and inspect live Rust Control Plane health.
        </p>
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        {/* Control Plane Health Card */}
        <section className="rounded-xl border border-[#E4E1EE] bg-white p-5 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Activity className="h-4 w-4 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
              <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
                Control Plane Telemetry Health
              </h2>
            </div>
            <button
              type="button"
              onClick={() => void probeHealth()}
              disabled={probing}
              className="inline-flex items-center gap-1.5 rounded-lg border border-[#E4E1EE] px-2.5 py-1 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 dark:border-[#1F2937] dark:text-slate-200"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${probing ? 'animate-spin' : ''}`} />
              Re-probe
            </button>
          </div>

          <dl className="mt-4 space-y-2.5 rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] p-4 font-mono text-xs tabular-nums dark:border-[#1F2937] dark:bg-[#0B0F19]">
            <div className="flex justify-between">
              <dt className="text-slate-500 dark:text-slate-400">Endpoint</dt>
              <dd className="text-slate-900 dark:text-slate-100">/api/v1/health</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-500 dark:text-slate-400">Status</dt>
              <dd className={health?.ok ? 'font-semibold text-emerald-600 dark:text-emerald-400' : 'text-amber-600 dark:text-amber-400'}>
                {health?.ok ? 'HEALTHY' : 'OFFLINE (SIMULATION)'}
              </dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-500 dark:text-slate-400">Service</dt>
              <dd className="text-slate-900 dark:text-slate-100">{health?.service ?? 'pummel-control-plane'}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-500 dark:text-slate-400">Version</dt>
              <dd className="text-slate-900 dark:text-slate-100">{health?.version ?? '1.0.0'}</dd>
            </div>
            <div className="flex justify-between">
              <dt className="text-slate-500 dark:text-slate-400">Probe Latency</dt>
              <dd className="text-slate-900 dark:text-slate-100">
                {health?.latencyMs ? `${health.latencyMs} ms` : '--'}
              </dd>
            </div>
          </dl>
        </section>

        {/* Appearance & Theme */}
        <section className="rounded-xl border border-[#E4E1EE] bg-white p-5 dark:border-[#1F2937] dark:bg-[#111827]">
          <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
            Visual Theme &amp; Contrast
          </h2>
          <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            PyCentric Royal Violet accent paired with WCAG 2.2 AA/AAA Obsidian Dark or Daylight Ivory surfaces.
          </p>

          <div className="mt-4 grid grid-cols-2 gap-3">
            <button
              type="button"
              onClick={() => setTheme('dark')}
              className={`flex flex-col items-start rounded-xl border p-4 text-left transition-colors ${
                theme === 'dark'
                  ? 'border-[#7C3AED] bg-violet-950/30 ring-1 ring-[#7C3AED]'
                  : 'border-[#E4E1EE] bg-[#F8F7FC] hover:border-violet-400 dark:border-[#1F2937] dark:bg-[#0B0F19]'
              }`}
            >
              <Moon className="h-4 w-4 text-violet-400" />
              <div className="mt-2 text-xs font-semibold text-slate-950 dark:text-slate-50">Obsidian Dark</div>
              <div className="mt-0.5 font-mono text-[11px] text-slate-500 dark:text-slate-400">#0B0F19 Canvas</div>
            </button>
            <button
              type="button"
              onClick={() => setTheme('light')}
              className={`flex flex-col items-start rounded-xl border p-4 text-left transition-colors ${
                theme === 'light'
                  ? 'border-[#5B21B6] bg-violet-50 ring-1 ring-[#5B21B6]'
                  : 'border-[#E4E1EE] bg-[#F8F7FC] hover:border-violet-400 dark:border-[#1F2937] dark:bg-[#0B0F19]'
              }`}
            >
              <Sun className="h-4 w-4 text-amber-500" />
              <div className="mt-2 text-xs font-semibold text-slate-950 dark:text-slate-50">Daylight Ivory</div>
              <div className="mt-0.5 font-mono text-[11px] text-slate-500 dark:text-slate-400">#F8F7FC Canvas</div>
            </button>
          </div>
        </section>

        {/* Anomaly Detection Thresholds */}
        <section className="rounded-xl border border-[#E4E1EE] bg-white p-5 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="flex items-center gap-2">
            <Sliders className="h-4 w-4 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
            <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
              Statistical Anomaly Detector
            </h2>
          </div>
          <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            Z-score sensitivity for real-time p95 latency spikes and throughput degradation alerts.
          </p>

          <div className="mt-4 space-y-4 text-xs">
            <label className="flex items-center justify-between">
              <span className="font-medium text-slate-800 dark:text-slate-200">Enable Automated Detection</span>
              <input
                type="checkbox"
                checked={anomalyConfig.enabled}
                onChange={(e) => updateAnomalyConfig({ enabled: e.target.checked })}
                className="h-4 w-4 accent-[#5B21B6]"
              />
            </label>
            <div>
              <div className="flex justify-between font-mono tabular-nums">
                <span className="font-sans font-medium text-slate-700 dark:text-slate-300">Rolling Window</span>
                <span className="text-slate-900 dark:text-slate-100">{anomalyConfig.windowSize} samples</span>
              </div>
              <input
                type="range"
                min={3}
                max={20}
                value={anomalyConfig.windowSize}
                onChange={(e) => updateAnomalyConfig({ windowSize: Number(e.target.value) })}
                className="mt-1.5 w-full accent-[#5B21B6]"
              />
            </div>
            <div>
              <div className="flex justify-between font-mono tabular-nums">
                <span className="font-sans font-medium text-slate-700 dark:text-slate-300">Sigma Threshold</span>
                <span className="text-slate-900 dark:text-slate-100">{anomalyConfig.sigmaThreshold.toFixed(1)} sigma</span>
              </div>
              <input
                type="range"
                min={1.0}
                max={4.0}
                step={0.1}
                value={anomalyConfig.sigmaThreshold}
                onChange={(e) => updateAnomalyConfig({ sigmaThreshold: Number(e.target.value) })}
                className="mt-1.5 w-full accent-[#5B21B6]"
              />
            </div>
          </div>
        </section>

        {/* RBAC / JWT Session Security */}
        <section className="rounded-xl border border-[#E4E1EE] bg-white p-5 dark:border-[#1F2937] dark:bg-[#111827]">
          <div className="flex items-center gap-2">
            <ShieldCheck className="h-4 w-4 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
            <h2 className="text-sm font-semibold text-slate-950 dark:text-slate-50">
              RBAC &amp; JWT Authentication Profile
            </h2>
          </div>
          <form onSubmit={handleSaveAuth} className="mt-4 space-y-3 text-xs">
            <div>
              <label htmlFor="settings-role" className="block font-medium text-slate-700 dark:text-slate-300">
                Operator Role
              </label>
              <input
                id="settings-role"
                type="text"
                value={role}
                onChange={(e) => setRole(e.target.value)}
                className="mt-1 w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
              />
            </div>
            <div>
              <label htmlFor="settings-token" className="block font-medium text-slate-700 dark:text-slate-300">
                API Bearer Token (Session-Scoped)
              </label>
              <input
                id="settings-token"
                type="password"
                value={token}
                onChange={(e) => setToken(e.target.value)}
                placeholder="Paste RS256/ES256 JWT token"
                className="mt-1 w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 font-mono text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
              />
            </div>
            <div className="flex items-center justify-between pt-1">
              {savedNotice ? (
                <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-600 dark:text-emerald-400">
                  <CheckCircle2 className="h-3.5 w-3.5" />
                  Session credentials saved
                </span>
              ) : (
                <span className="text-[11px] text-slate-500 dark:text-slate-400">
                  Loopback bind: 127.0.0.1
                </span>
              )}
              <button
                type="submit"
                className="rounded-lg bg-[#5B21B6] px-4 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-[#7C3AED]"
              >
                Save Credentials
              </button>
            </div>
          </form>
        </section>
      </div>
    </div>
  );
}
