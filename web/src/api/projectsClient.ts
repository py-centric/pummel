export interface ControlPlaneHealth {
  ok: boolean;
  service: string;
  version: string;
  bind: string;
  latencyMs?: number;
}

export interface ProjectScenarioRecord {
  id: string;
  name: string;
  description?: string;
  yaml: string;
  created_at?: string;
  updated_at?: string;
}

export type ProjectRunOutcome = 'running' | 'completed' | 'failed' | 'aborted';

export interface ProjectRunRecord {
  id: string;
  scenario_id?: string | null;
  scenario_name: string;
  status?: ProjectRunOutcome;
  started_at?: string;
  duration_sec: number;
  total_requests: number;
  total_failures: number;
  avg_ms: number;
  p50_ms?: number;
  p95_ms: number;
  p99_ms: number;
  notes?: string;
  created_at?: string;
  recorded_at?: string;
  offline?: boolean;
}

export interface ProjectWorkspace {
  slug: string;
  name: string;
  description: string;
  root_path?: string | null;
  tags?: string[];
  scenarios?: ProjectScenarioRecord[];
  runs?: ProjectRunRecord[];
  created_at?: string;
  updated_at?: string;
  offline?: boolean;
}

export interface ProjectsListResponse {
  active_slug: string;
  projects: ProjectWorkspace[];
  offline?: boolean;
}

export interface NewProjectRunInput {
  scenario_id?: string | null;
  scenario_name: string;
  status?: ProjectRunOutcome;
  duration_sec: number;
  total_requests: number;
  total_failures: number;
  avg_ms: number;
  p50_ms?: number;
  p95_ms: number;
  p99_ms: number;
  notes?: string;
}

export interface UpsertProjectScenarioInput {
  id?: string;
  name: string;
  description?: string;
  yaml: string;
}

export interface RunValidationResult {
  valid: boolean;
  warnings: string[];
  errors: string[];
  offline?: boolean;
}

export interface PostRunAnalysis {
  grade: string;
  total_requests: number;
  total_failures: number;
  fail_rate_pct: number;
  avg_ms: number;
  p95_ms: number;
  p99_ms: number;
  peak_rps: number;
  anomaly_count: number;
  recommendations: string[];
}

export interface RunAnomalyRecord {
  id?: string;
  metric: string;
  severity: string;
  summary?: string;
  message?: string;
  observed?: number;
  expected?: number;
  z_score?: number;
}

export interface RunAnalysisResponse {
  analysis: PostRunAnalysis;
  anomalies: RunAnomalyRecord[];
}

const TOKEN_STORAGE_KEY = 'pummel-operator-jwt';
const ROLE_STORAGE_KEY = 'pummel-operator-role';
const ENDPOINT_STORAGE_KEY = 'pummel-control-plane-endpoint';
const LOCAL_PROJECTS_STORAGE_KEY = 'pummel-local-control-plane-projects-v1';
const DEFAULT_OPERATOR_ROLE = 'SRE Lead (RBAC: admin)';
const FALLBACK_HTTP_STATUSES = new Set([404, 405, 502, 503, 504]);

let memoryLocalProjects: ProjectsListResponse | null = null;

class ControlPlaneHttpError extends Error {
  constructor(readonly status: number) {
    super(`Control Plane returned HTTP ${status}`);
    this.name = 'ControlPlaneHttpError';
  }
}

interface RequestOptions {
  method?: 'GET' | 'POST' | 'DELETE';
  body?: string;
  headers?: Record<string, string>;
  timeoutMs?: number;
}

export function getStoredOperatorToken(): string {
  if (typeof window === 'undefined') return '';
  try {
    return window.sessionStorage.getItem(TOKEN_STORAGE_KEY) ?? '';
  } catch {
    return '';
  }
}

export function setStoredOperatorToken(token: string): void {
  if (typeof window === 'undefined') return;
  try {
    if (token.trim()) {
      window.sessionStorage.setItem(TOKEN_STORAGE_KEY, token.trim());
    } else {
      window.sessionStorage.removeItem(TOKEN_STORAGE_KEY);
    }
  } catch {
    // Session storage can be unavailable in restricted browser contexts.
  }
}

export function getStoredOperatorRole(): string {
  if (typeof window === 'undefined') return DEFAULT_OPERATOR_ROLE;
  try {
    return window.sessionStorage.getItem(ROLE_STORAGE_KEY) ?? DEFAULT_OPERATOR_ROLE;
  } catch {
    return DEFAULT_OPERATOR_ROLE;
  }
}

export function setStoredOperatorRole(role: string): void {
  if (typeof window === 'undefined') return;
  try {
    window.sessionStorage.setItem(ROLE_STORAGE_KEY, role.trim() || DEFAULT_OPERATOR_ROLE);
  } catch {
    // Session storage can be unavailable in restricted browser contexts.
  }
}

export function getStoredControlPlaneEndpoint(): string {
  if (typeof window === 'undefined') return '';
  try {
    return normalizeControlPlaneEndpoint(
      window.localStorage.getItem(ENDPOINT_STORAGE_KEY) ?? ''
    );
  } catch {
    return '';
  }
}

export function normalizeControlPlaneEndpoint(endpoint: string): string {
  const trimmed = endpoint.trim();
  if (!trimmed || trimmed === '/') return '';
  return trimmed.replace(/\/+$/, '');
}

export function isValidControlPlaneEndpoint(endpoint: string): boolean {
  const normalized = normalizeControlPlaneEndpoint(endpoint);
  if (!normalized) return true;
  if (normalized.startsWith('/') && !normalized.startsWith('//')) return true;
  try {
    const url = new URL(normalized);
    return (url.protocol === 'http:' || url.protocol === 'https:') && !url.search && !url.hash;
  } catch {
    return false;
  }
}

export function setStoredControlPlaneEndpoint(endpoint: string): void {
  if (typeof window === 'undefined') return;
  const normalized = normalizeControlPlaneEndpoint(endpoint);
  try {
    if (normalized) {
      window.localStorage.setItem(ENDPOINT_STORAGE_KEY, normalized);
    } else {
      window.localStorage.removeItem(ENDPOINT_STORAGE_KEY);
    }
  } catch {
    // Endpoint persistence is optional when storage is restricted.
  }
}

export function getControlPlaneApiUrl(path: string): string {
  const endpoint = getStoredControlPlaneEndpoint();
  const normalizedPath = path.startsWith('/') ? path : `/${path}`;
  return `${endpoint}${normalizedPath}`;
}

function buildAuthHeaders(extra?: Record<string, string>): Record<string, string> {
  const headers: Record<string, string> = { ...extra };
  const token = getStoredOperatorToken();
  if (token) headers.Authorization = `Bearer ${token}`;
  return headers;
}

async function requestJson<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const response = await fetch(getControlPlaneApiUrl(path), {
    method: options.method ?? 'GET',
    headers: buildAuthHeaders(options.headers),
    body: options.body,
    signal: AbortSignal.timeout(options.timeoutMs ?? 3000),
  });
  if (!response.ok) throw new ControlPlaneHttpError(response.status);
  return (await response.json()) as T;
}

function canUseLocalFallback(error: unknown): boolean {
  return (
    !(error instanceof ControlPlaneHttpError) || FALLBACK_HTTP_STATUSES.has(error.status)
  );
}

function createDefaultLocalProjects(): ProjectsListResponse {
  const now = new Date().toISOString();
  return {
    active_slug: 'default',
    projects: [
      {
        slug: 'default',
        name: 'Default Workspace',
        description: 'Local Pummel load-testing workspace',
        scenarios: [],
        runs: [],
        created_at: now,
        updated_at: now,
        offline: true,
      },
    ],
    offline: true,
  };
}

function cloneProjects(document: ProjectsListResponse): ProjectsListResponse {
  return JSON.parse(JSON.stringify(document)) as ProjectsListResponse;
}

function readLocalProjects(): ProjectsListResponse {
  if (typeof window !== 'undefined') {
    try {
      const raw = window.localStorage.getItem(LOCAL_PROJECTS_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as ProjectsListResponse;
        if (Array.isArray(parsed.projects) && parsed.projects.length > 0) {
          const projects = parsed.projects
            .filter((project) => project && typeof project.slug === 'string')
            .map((project) => ({
              ...project,
              scenarios: Array.isArray(project.scenarios) ? project.scenarios : [],
              runs: Array.isArray(project.runs) ? project.runs : [],
              offline: true as const,
            }));
          if (projects.length > 0) {
            const activeSlug = projects.some((project) => project.slug === parsed.active_slug)
              ? parsed.active_slug
              : projects[0].slug;
            memoryLocalProjects = {
              active_slug: activeSlug,
              projects,
              offline: true,
            };
            return cloneProjects(memoryLocalProjects);
          }
        }
      }
    } catch {
      // Fall through to the in-memory local workspace.
    }
  }

  if (!memoryLocalProjects) memoryLocalProjects = createDefaultLocalProjects();
  return cloneProjects(memoryLocalProjects);
}

function writeLocalProjects(document: ProjectsListResponse): void {
  memoryLocalProjects = cloneProjects({ ...document, offline: true });
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(
      LOCAL_PROJECTS_STORAGE_KEY,
      JSON.stringify(memoryLocalProjects)
    );
  } catch {
    // The in-memory copy still preserves local state for this browser session.
  }
}

export function getLocalProjectsSnapshot(): ProjectsListResponse {
  return readLocalProjects();
}

function slugify(value: string): string {
  return value
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '') || 'workspace';
}

function uniqueLocalSlug(name: string, projects: ProjectWorkspace[]): string {
  const base = slugify(name);
  const existing = new Set(projects.map((project) => project.slug));
  if (!existing.has(base)) return base;
  let suffix = 2;
  while (existing.has(`${base}-${suffix}`)) suffix += 1;
  return `${base}-${suffix}`;
}

function createLocalId(prefix: string): string {
  const uuid = globalThis.crypto?.randomUUID?.() ??
    `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
  return `${prefix}-${uuid}`;
}

function createLocalProject(name: string, description: string): ProjectWorkspace {
  const document = readLocalProjects();
  const now = new Date().toISOString();
  const project: ProjectWorkspace = {
    slug: uniqueLocalSlug(name, document.projects),
    name: name.trim(),
    description: description.trim() || 'Enterprise load test workspace',
    scenarios: [],
    runs: [],
    created_at: now,
    updated_at: now,
    offline: true,
  };
  document.projects = [project, ...document.projects];
  document.active_slug = project.slug;
  writeLocalProjects(document);
  return project;
}

function selectLocalProject(slug: string): ProjectWorkspace | null {
  const document = readLocalProjects();
  const project = document.projects.find((candidate) => candidate.slug === slug);
  if (!project) return null;
  document.active_slug = slug;
  writeLocalProjects(document);
  return { ...project, offline: true };
}

function listLocalRuns(slug: string): ProjectRunRecord[] {
  const document = readLocalProjects();
  const project = document.projects.find((candidate) => candidate.slug === slug);
  return (project?.runs ?? []).map((run) => ({ ...run, offline: true }));
}

function recordLocalRun(
  slug: string,
  payload: NewProjectRunInput
): ProjectRunRecord | null {
  const document = readLocalProjects();
  const project = document.projects.find((candidate) => candidate.slug === slug);
  if (!project) return null;
  const now = new Date().toISOString();
  const record: ProjectRunRecord = {
    ...payload,
    id: createLocalId('local-run'),
    started_at: now,
    created_at: now,
    recorded_at: now,
    offline: true,
  };
  project.runs = [record, ...(project.runs ?? [])];
  project.updated_at = now;
  document.active_slug = slug;
  writeLocalProjects(document);
  return record;
}

function deleteLocalRun(slug: string, runId: string): boolean {
  const document = readLocalProjects();
  const project = document.projects.find((candidate) => candidate.slug === slug);
  if (!project) return false;
  const previousLength = project.runs?.length ?? 0;
  project.runs = (project.runs ?? []).filter((run) => run.id !== runId);
  if (project.runs.length === previousLength) return false;
  writeLocalProjects(document);
  return true;
}

export async function fetchControlPlaneHealth(): Promise<ControlPlaneHealth | null> {
  const started = performance.now();
  try {
    const data = await requestJson<ControlPlaneHealth>('/api/v1/health', {
      timeoutMs: 2500,
    });
    return {
      ...data,
      latencyMs: Math.max(1, Math.round(performance.now() - started)),
    };
  } catch {
    return null;
  }
}

export async function fetchProjects(): Promise<ProjectsListResponse | null> {
  try {
    return await requestJson<ProjectsListResponse>('/api/projects');
  } catch (error) {
    return canUseLocalFallback(error) ? readLocalProjects() : null;
  }
}

export async function createProject(
  name: string,
  description: string
): Promise<ProjectWorkspace | null> {
  try {
    return await requestJson<ProjectWorkspace>('/api/projects', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name, description }),
    });
  } catch (error) {
    return canUseLocalFallback(error) ? createLocalProject(name, description) : null;
  }
}

export async function selectProject(slug: string): Promise<ProjectWorkspace | null> {
  try {
    return await requestJson<ProjectWorkspace>(
      `/api/projects/${encodeURIComponent(slug)}/select`,
      { method: 'POST' }
    );
  } catch (error) {
    return canUseLocalFallback(error) ? selectLocalProject(slug) : null;
  }
}

export async function fetchProjectScenarios(
  slug: string
): Promise<ProjectScenarioRecord[] | null> {
  try {
    return await requestJson<ProjectScenarioRecord[]>(
      `/api/projects/${encodeURIComponent(slug)}/scenarios`
    );
  } catch (error) {
    if (!canUseLocalFallback(error)) return null;
    const project = readLocalProjects().projects.find((candidate) => candidate.slug === slug);
    return project?.scenarios ?? [];
  }
}

export async function upsertProjectScenario(
  slug: string,
  payload: UpsertProjectScenarioInput
): Promise<ProjectScenarioRecord | null> {
  try {
    return await requestJson<ProjectScenarioRecord>(
      `/api/projects/${encodeURIComponent(slug)}/scenarios`,
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      }
    );
  } catch (error) {
    if (!canUseLocalFallback(error)) return null;
    const document = readLocalProjects();
    const project = document.projects.find((candidate) => candidate.slug === slug);
    if (!project) return null;
    const now = new Date().toISOString();
    const existing = project.scenarios?.find((scenario) => scenario.id === payload.id);
    const scenario: ProjectScenarioRecord = {
      ...payload,
      id: existing?.id ?? payload.id ?? createLocalId('local-scenario'),
      created_at: existing?.created_at ?? now,
      updated_at: now,
    };
    project.scenarios = [
      scenario,
      ...(project.scenarios ?? []).filter((candidate) => candidate.id !== scenario.id),
    ];
    writeLocalProjects(document);
    return scenario;
  }
}

export async function fetchProjectRuns(slug: string): Promise<ProjectRunRecord[] | null> {
  try {
    const data = await requestJson<ProjectRunRecord[]>(
      `/api/projects/${encodeURIComponent(slug)}/runs`
    );
    return Array.isArray(data) ? data : [];
  } catch (error) {
    return canUseLocalFallback(error) ? listLocalRuns(slug) : null;
  }
}

export async function recordProjectRun(
  slug: string,
  payload: NewProjectRunInput
): Promise<ProjectRunRecord | null> {
  try {
    return await requestJson<ProjectRunRecord>(
      `/api/projects/${encodeURIComponent(slug)}/runs`,
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      }
    );
  } catch (error) {
    return canUseLocalFallback(error) ? recordLocalRun(slug, payload) : null;
  }
}

export async function deleteProjectRun(slug: string, runId: string): Promise<boolean> {
  try {
    const response = await fetch(
      getControlPlaneApiUrl(
        `/api/projects/${encodeURIComponent(slug)}/runs/${encodeURIComponent(runId)}`
      ),
      {
        method: 'DELETE',
        headers: buildAuthHeaders(),
        signal: AbortSignal.timeout(3000),
      }
    );
    if (response.ok) return true;
    return FALLBACK_HTTP_STATUSES.has(response.status)
      ? deleteLocalRun(slug, runId)
      : false;
  } catch {
    return deleteLocalRun(slug, runId);
  }
}

export async function validateRunConfiguration(
  yaml: string
): Promise<RunValidationResult | null> {
  try {
    const response = await fetch(getControlPlaneApiUrl('/api/v1/runs/validate'), {
      method: 'POST',
      headers: buildAuthHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({ yaml }),
      signal: AbortSignal.timeout(5000),
    });
    if (response.ok || response.status === 400) {
      return (await response.json()) as RunValidationResult;
    }
    if (!FALLBACK_HTTP_STATUSES.has(response.status)) return null;
  } catch {
    // Use the explicit local preflight result below.
  }

  const trimmed = yaml.trim();
  return {
    valid: trimmed.length > 0,
    errors: trimmed ? [] : ['Scenario YAML is empty.'],
    warnings: [
      'Control Plane offline. Local preflight only checks for non-empty YAML; reconnect for full schema and engine validation.',
    ],
    offline: true,
  };
}

export async function fetchRunAnalysis(): Promise<RunAnalysisResponse | null> {
  try {
    return await requestJson<RunAnalysisResponse>('/api/v1/runs/analysis', {
      timeoutMs: 5000,
    });
  } catch {
    return null;
  }
}
