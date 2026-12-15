import React, { useCallback, useEffect, useState } from 'react';
import {
  Check,
  Copy,
  Eye,
  EyeOff,
  KeyRound,
  Layers,
  Plus,
  RefreshCw,
  Shield,
  UserCheck,
  X,
} from 'lucide-react';
import {
  createProject,
  fetchControlPlaneHealth,
  fetchProjects,
  getControlPlaneApiUrl,
  getLocalProjectsSnapshot,
  getStoredOperatorRole,
  getStoredOperatorToken,
  selectProject,
  setStoredOperatorRole,
  setStoredOperatorToken,
  type ControlPlaneHealth,
  type ProjectWorkspace,
} from '../api/projectsClient';

const DEFAULT_OFFLINE_PROJECT: ProjectWorkspace = {
  slug: 'default',
  name: 'Default Workspace',
  description: 'Local Pummel load-testing workspace',
};

const RBAC_ROLES = [
  'SRE Lead (RBAC: admin)',
  'Performance Engineer (RBAC: operator)',
  'Release Auditor (RBAC: viewer)',
];

export function EnterpriseSessionBar() {
  const [projects, setProjects] = useState<ProjectWorkspace[]>([DEFAULT_OFFLINE_PROJECT]);
  const [activeSlug, setActiveSlug] = useState<string>('default');
  const [health, setHealth] = useState<ControlPlaneHealth | null>(null);
  const [loading, setLoading] = useState<boolean>(true);

  const [newProjectOpen, setNewProjectOpen] = useState(false);
  const [newName, setNewName] = useState('');
  const [newDesc, setNewDesc] = useState('');
  const [creating, setCreating] = useState(false);
  const [workspaceError, setWorkspaceError] = useState<string | null>(null);

  const [drawerOpen, setDrawerOpen] = useState(false);
  const [token, setToken] = useState<string>(() => getStoredOperatorToken());
  const [role, setRole] = useState<string>(() => getStoredOperatorRole());
  const [showToken, setShowToken] = useState(false);
  const [copied, setCopied] = useState(false);

  const refreshAll = useCallback(async () => {
    setLoading(true);
    const [nextHealth, projectResponse] = await Promise.all([
      fetchControlPlaneHealth(),
      fetchProjects(),
    ]);
    const nextProjects = projectResponse ?? getLocalProjectsSnapshot();
    setHealth(nextHealth);
    if (Array.isArray(nextProjects.projects) && nextProjects.projects.length > 0) {
      setProjects(nextProjects.projects);
      setActiveSlug(nextProjects.active_slug || nextProjects.projects[0].slug);
    }
    setWorkspaceError(
      projectResponse
        ? null
        : 'Workspace API request was rejected. Local workspace state remains available.'
    );
    setLoading(false);
  }, []);

  useEffect(() => {
    void refreshAll();
    const healthTimer = window.setInterval(() => {
      void fetchControlPlaneHealth().then(setHealth);
    }, 30000);
    return () => window.clearInterval(healthTimer);
  }, [refreshAll]);

  useEffect(() => {
    const onSessionChanged = () => {
      setToken(getStoredOperatorToken());
      setRole(getStoredOperatorRole());
      void refreshAll();
    };
    window.addEventListener('pummel:operator-session-changed', onSessionChanged);
    return () =>
      window.removeEventListener('pummel:operator-session-changed', onSessionChanged);
  }, [refreshAll]);

  useEffect(() => {
    if (!drawerOpen && !newProjectOpen) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setDrawerOpen(false);
        setNewProjectOpen(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [drawerOpen, newProjectOpen]);

  const handleSelectWorkspace = async (slug: string) => {
    const previousSlug = activeSlug;
    setActiveSlug(slug);
    setWorkspaceError(null);
    const selected = await selectProject(slug);
    if (!selected) {
      setActiveSlug(previousSlug);
      setWorkspaceError('Unable to switch this workspace. Check the Control Plane connection.');
      return;
    }
    window.dispatchEvent(new CustomEvent('pummel:workspace-changed', { detail: { slug } }));
  };

  const handleCreateWorkspace = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    setCreating(true);
    setWorkspaceError(null);
    const created = await createProject(
      newName.trim(),
      newDesc.trim() || 'Enterprise load test workspace'
    );
    if (created) {
      const selected = await selectProject(created.slug);
      if (selected) {
        setNewName('');
        setNewDesc('');
        setNewProjectOpen(false);
        await refreshAll();
        window.dispatchEvent(
          new CustomEvent('pummel:workspace-changed', { detail: { slug: created.slug } })
        );
      } else {
        setWorkspaceError('Workspace was created but could not be selected.');
      }
    } else {
      setWorkspaceError('Unable to create the workspace. Review API access and try again.');
    }
    setCreating(false);
  };

  const handleSaveSession = () => {
    setStoredOperatorToken(token);
    setStoredOperatorRole(role);
    window.dispatchEvent(new CustomEvent('pummel:operator-session-changed'));
    setShowToken(false);
    setDrawerOpen(false);
  };

  const handleCancelSession = () => {
    setToken(getStoredOperatorToken());
    setRole(getStoredOperatorRole());
    setShowToken(false);
    setDrawerOpen(false);
  };

  const handleCopyToken = async () => {
    if (!token) return;
    try {
      await navigator.clipboard.writeText(token);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Ignore clipboard permission errors
    }
  };

  return (
    <div className="relative flex items-center gap-2">
      {workspaceError && !newProjectOpen && (
        <div
          role="alert"
          className="absolute right-0 top-11 z-40 flex w-80 max-w-[calc(100vw-2rem)] items-start justify-between gap-3 rounded-lg border border-red-200 bg-white p-3 text-xs text-red-800 shadow-xl dark:border-red-900 dark:bg-[#111827] dark:text-red-200"
        >
          <span>{workspaceError}</span>
          <button
            type="button"
            onClick={() => setWorkspaceError(null)}
            aria-label="Dismiss workspace error"
            className="shrink-0 rounded p-0.5 transition-colors hover:bg-red-50 dark:hover:bg-red-950/40"
          >
            <X className="h-3.5 w-3.5" aria-hidden="true" />
          </button>
        </div>
      )}

      {/* Tenant / Workspace Switcher */}
      <div className="flex items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-2 py-1 dark:border-[#1F2937] dark:bg-[#0B0F19]">
        <Layers className="h-3.5 w-3.5 shrink-0 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
        <label htmlFor="project-switcher" className="sr-only">
          Active Workspace
        </label>
        <select
          id="project-switcher"
          value={activeSlug}
          onChange={(e) => void handleSelectWorkspace(e.target.value)}
          className="max-w-[96px] truncate bg-transparent text-xs font-semibold text-slate-900 focus:outline-none dark:text-slate-100 sm:max-w-[140px]"
        >
          {projects.map((p) => (
            <option key={p.slug} value={p.slug} className="bg-white text-slate-900 dark:bg-[#111827] dark:text-slate-100">
              {p.name}
            </option>
          ))}
        </select>
        <button
          type="button"
          onClick={() => {
            setWorkspaceError(null);
            setNewProjectOpen(true);
          }}
          title="Create Workspace"
          aria-label="Create Workspace"
          className="inline-flex h-5 w-5 items-center justify-center rounded text-slate-500 transition-colors hover:bg-violet-100 hover:text-[#5B21B6] dark:text-slate-400 dark:hover:bg-violet-950 dark:hover:text-violet-300"
        >
          <Plus className="h-3.5 w-3.5" />
        </button>
      </div>

      {/* Control Plane Live Status Pill */}
      <button
        type="button"
        onClick={() => void refreshAll()}
        title={
          health
            ? `Control Plane v${health.version} (${health.bind}) - ${health.latencyMs ?? 1}ms`
            : 'Control Plane offline (local simulation mode)'
        }
        className="hidden items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-2.5 py-1.5 text-[11px] font-medium text-slate-700 transition-colors hover:border-violet-300 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-700 2xl:inline-flex"
      >
        <span
          className={`h-2 w-2 rounded-full ${
            loading
              ? 'bg-amber-400'
              : health?.ok
                ? 'bg-emerald-500'
                : 'bg-slate-400 dark:bg-slate-600'
          }`}
          aria-hidden="true"
        />
        <span className="font-mono tabular-nums">
          {health?.ok ? `CP ${health.latencyMs ?? 1}ms` : 'Local Sim'}
        </span>
      </button>

      {/* RBAC / JWT Session Drawer Trigger */}
      <button
        type="button"
        onClick={() => setDrawerOpen(true)}
        aria-label="Operator session and API token"
        title="Operator session & RBAC/JWT token"
        className="inline-flex h-8 sm:h-9 items-center gap-1.5 rounded-lg border border-[#E4E1EE] bg-white px-2 sm:px-2.5 text-xs font-medium text-slate-700 transition-colors hover:border-violet-400 hover:text-slate-950 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-600 dark:hover:text-white"
      >
        <Shield className="h-3.5 w-3.5 text-[#5B21B6] dark:text-violet-400" aria-hidden="true" />
        <span className="hidden max-w-[110px] truncate xl:inline">
          {role.split(' (')[0]}
        </span>
      </button>

      {/* New Workspace Modal */}
      {newProjectOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/70 p-4 backdrop-blur-xs"
          role="dialog"
          aria-modal="true"
          aria-labelledby="create-workspace-title"
          onClick={() => setNewProjectOpen(false)}
        >
          <form
            onSubmit={(e) => void handleCreateWorkspace(e)}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-md rounded-xl border border-[#E4E1EE] bg-white p-5 shadow-2xl dark:border-[#1F2937] dark:bg-[#111827]"
          >
            <div className="flex items-center justify-between">
              <h2 id="create-workspace-title" className="text-sm font-semibold text-slate-950 dark:text-slate-50">
                Create Tenant Workspace
              </h2>
              <button
                type="button"
                onClick={() => setNewProjectOpen(false)}
                aria-label="Close modal"
                className="rounded-lg p-1 text-slate-400 transition-colors hover:bg-slate-100 hover:text-slate-900 dark:hover:bg-slate-800 dark:hover:text-slate-100"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
              Isolate load-testing scenarios, SLA baselines, and run history per service or tenant.
            </p>
            {workspaceError && (
              <div
                role="alert"
                className="mt-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-800 dark:border-red-900 dark:bg-red-950/40 dark:text-red-200"
              >
                {workspaceError}
              </div>
            )}
            <div className="mt-4 space-y-3">
              <div>
                <label htmlFor="ws-name" className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Workspace Name
                </label>
                <input
                  id="ws-name"
                  type="text"
                  required
                  value={newName}
                  onChange={(e) => setNewName(e.target.value)}
                  placeholder="Payments Gateway Prod"
                  className="mt-1 w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
                />
              </div>
              <div>
                <label htmlFor="ws-desc" className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Description
                </label>
                <input
                  id="ws-desc"
                  type="text"
                  value={newDesc}
                  onChange={(e) => setNewDesc(e.target.value)}
                  placeholder="PCI checkout and ISO-20022 throughput benchmarks"
                  className="mt-1 w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
                />
              </div>
            </div>
            <div className="mt-5 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setNewProjectOpen(false)}
                className="rounded-lg border border-[#E4E1EE] px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-[#1F2937] dark:text-slate-300 dark:hover:bg-slate-800"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={creating || !newName.trim()}
                className="rounded-lg bg-[#5B21B6] px-3.5 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-[#7C3AED] disabled:opacity-50"
              >
                {creating ? 'Creating...' : 'Create Workspace'}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* Operator Session & RBAC / JWT Drawer */}
      {drawerOpen && (
        <div
          className="fixed inset-0 z-50 flex justify-end bg-slate-950/70 backdrop-blur-xs"
          role="dialog"
          aria-modal="true"
          aria-labelledby="session-drawer-title"
          onClick={() => setDrawerOpen(false)}
        >
          <div
            className="flex h-full w-full max-w-md flex-col border-l border-[#E4E1EE] bg-white shadow-2xl dark:border-[#1F2937] dark:bg-[#111827]"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between border-b border-[#E4E1EE] px-5 py-4 dark:border-[#1F2937]">
              <div className="flex items-center gap-2.5">
                <span className="inline-flex h-8 w-8 items-center justify-center rounded-lg bg-violet-100 text-[#5B21B6] dark:bg-violet-950 dark:text-violet-300">
                  <UserCheck className="h-4 w-4" aria-hidden="true" />
                </span>
                <div>
                  <h2 id="session-drawer-title" className="text-sm font-semibold text-slate-950 dark:text-slate-50">
                    Operator Session &amp; RBAC
                  </h2>
                  <p className="text-xs text-slate-500 dark:text-slate-400">
                    Tenant isolation &amp; JWT bearer configuration
                  </p>
                  <span className="mt-1 inline-flex items-center gap-1 rounded border border-violet-200 bg-violet-50 px-1.5 py-0.5 text-[10px] font-semibold text-violet-700 dark:border-violet-800 dark:bg-violet-950/60 dark:text-violet-300">
                    <Shield className="h-2.5 w-2.5" aria-hidden="true" />
                    Tenant isolated: {activeSlug}
                  </span>
                </div>
              </div>
              <button
                type="button"
                onClick={() => setDrawerOpen(false)}
                aria-label="Close session drawer"
                className="rounded-lg p-1.5 text-slate-500 transition-colors hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-100"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="flex-1 space-y-5 overflow-y-auto p-5 text-xs">
              <div className="rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] p-4 dark:border-[#1F2937] dark:bg-[#0B0F19]">
                <div className="flex items-center justify-between">
                  <span className="font-semibold text-slate-900 dark:text-slate-100">
                    Control Plane Endpoint
                  </span>
                  <button
                    type="button"
                    onClick={() => void refreshAll()}
                    className="inline-flex items-center gap-1 text-[11px] font-medium text-[#5B21B6] hover:underline dark:text-violet-400"
                  >
                    <RefreshCw className="h-3 w-3" />
                    Probe
                  </button>
                </div>
                <dl className="mt-3 space-y-1.5 font-mono text-[11px] tabular-nums">
                  <div className="flex items-start justify-between gap-3">
                    <dt className="shrink-0 text-slate-500 dark:text-slate-400">Health URL</dt>
                    <dd className="break-all text-right text-slate-800 dark:text-slate-200">
                      {getControlPlaneApiUrl('/api/v1/health')}
                    </dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500 dark:text-slate-400">Status</dt>
                    <dd className={health?.ok ? 'font-semibold text-emerald-600 dark:text-emerald-400' : 'text-amber-600 dark:text-amber-400'}>
                      {health?.ok ? 'CONNECTED (HTTP 200)' : 'OFFLINE / SIM MODE'}
                    </dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500 dark:text-slate-400">Bind</dt>
                    <dd className="text-slate-800 dark:text-slate-200">{health?.bind ?? '127.0.0.1'}</dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500 dark:text-slate-400">Active Tenant</dt>
                    <dd className="text-slate-800 dark:text-slate-200">{activeSlug}</dd>
                  </div>
                </dl>
              </div>

              <div>
                <label htmlFor="rbac-role-select" className="block font-semibold text-slate-900 dark:text-slate-100">
                  Operator Role Profile
                </label>
                <p className="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
                  Applied to audit trail exports and RBAC-protected control plane operations.
                </p>
                <select
                  id="rbac-role-select"
                  value={role}
                  onChange={(e) => setRole(e.target.value)}
                  className="mt-2 w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
                >
                  {RBAC_ROLES.map((r) => (
                    <option key={r} value={r}>
                      {r}
                    </option>
                  ))}
                </select>
              </div>

              <div>
                <div className="flex items-center justify-between">
                  <label htmlFor="jwt-bearer-input" className="flex items-center gap-1.5 font-semibold text-slate-900 dark:text-slate-100">
                    <KeyRound className="h-3.5 w-3.5 text-[#5B21B6] dark:text-violet-400" />
                    JWT Bearer Token (Optional)
                  </label>
                  {token && (
                    <button
                      type="button"
                      onClick={() => void handleCopyToken()}
                      className="inline-flex items-center gap-1 text-[11px] font-medium text-[#5B21B6] hover:underline dark:text-violet-400"
                    >
                      {copied ? <Check className="h-3 w-3" /> : <Copy className="h-3 w-3" />}
                      {copied ? 'Copied' : 'Copy'}
                    </button>
                  )}
                </div>
                <p className="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
                  Stored strictly in browser sessionStorage; sent as Authorization: Bearer on API requests.
                </p>
                <div className="relative mt-2">
                  <input
                    id="jwt-bearer-input"
                    type={showToken ? 'text' : 'password'}
                    value={token}
                    onChange={(e) => setToken(e.target.value)}
                    placeholder="eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9..."
                    autoComplete="off"
                    spellCheck={false}
                    className="w-full rounded-lg border border-[#E4E1EE] bg-[#F8F7FC] px-3 py-2 pr-10 font-mono text-xs text-slate-900 focus:border-[#7C3AED] focus:outline-none dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-100"
                  />
                  <button
                    type="button"
                    onClick={() => setShowToken((current) => !current)}
                    aria-label={showToken ? 'Mask JWT bearer token' : 'Show JWT bearer token'}
                    className="absolute inset-y-0 right-0 inline-flex w-9 items-center justify-center rounded-r-lg text-slate-500 transition-colors hover:text-violet-700 dark:text-slate-400 dark:hover:text-violet-400"
                  >
                    {showToken ? (
                      <EyeOff className="h-3.5 w-3.5" aria-hidden="true" />
                    ) : (
                      <Eye className="h-3.5 w-3.5" aria-hidden="true" />
                    )}
                  </button>
                </div>
                <span className="sr-only" aria-live="polite">
                  {copied ? 'JWT bearer token copied to clipboard.' : ''}
                </span>
              </div>
            </div>

            <div className="flex items-center justify-end gap-2 border-t border-[#E4E1EE] px-5 py-3.5 dark:border-[#1F2937]">
              <button
                type="button"
                onClick={handleCancelSession}
                className="rounded-lg border border-[#E4E1EE] px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-[#1F2937] dark:text-slate-300 dark:hover:bg-slate-800"
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={handleSaveSession}
                className="rounded-lg bg-[#5B21B6] px-4 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-[#7C3AED]"
              >
                Save Session
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
