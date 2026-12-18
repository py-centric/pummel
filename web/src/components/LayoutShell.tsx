import React, { useEffect, useRef, useState } from 'react';
import { NavLink, useLocation, useNavigate } from 'react-router-dom';
import {
  Activity,
  FileCode2,
  History,
  Keyboard,
  Menu,
  Moon,
  Play,
  Settings,
  ShieldCheck,
  Square,
  Sun,
  Terminal,
  X,
} from 'lucide-react';
import { usePummel } from '../context/PummelContext';
import { useTheme } from '../context/ThemeContext';
import { GlobalSearch } from './GlobalSearch';
import { EnterpriseSessionBar } from './EnterpriseSessionBar';
import { KeyboardShortcutsModal } from './KeyboardShortcutsModal';
import { AccountModal, loadPummelAccount, type PummelAccount } from './AccountModal';

interface NavItem {
  to: string;
  label: string;
  description: string;
  icon: React.ComponentType<{ className?: string }>;
}

const NAV_ITEMS: NavItem[] = [
  {
    to: '/',
    label: 'Live Execution',
    description: 'Cluster, latency & TUI',
    icon: Terminal,
  },
  {
    to: '/workspace',
    label: 'Scenario Builder',
    description: 'YAML/TOML, validate & export',
    icon: FileCode2,
  },
  {
    to: '/runs',
    label: 'Run History',
    description: 'Compare p95/p99 & reports',
    icon: History,
  },
  {
    to: '/compliance',
    label: 'Compliance & SLA',
    description: 'FR/NFR matrix & JUnit XML',
    icon: ShieldCheck,
  },
  {
    to: '/settings',
    label: 'Settings',
    description: 'Health, RBAC & thresholds',
    icon: Settings,
  },
];

const ROUTE_TITLES: Record<string, { section: string; page: string }> = {
  '/': { section: 'Execution', page: 'Live Execution & Cluster' },
  '/workspace': { section: 'Authoring', page: 'Scenario Builder' },
  '/runs': { section: 'Analytics', page: 'Run History & Comparison' },
  '/compliance': { section: 'Governance', page: 'Compliance & SLA Audit' },
  '/settings': { section: 'Administration', page: 'Enterprise Settings' },
};

const ONBOARDING_STORAGE_KEY = 'pummel-ga-onboarding-dismissed';

export function LayoutShell({ children }: { children: React.ReactNode }) {
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [accountOpen, setAccountOpen] = useState(false);
  const [account, setAccount] = useState<PummelAccount | null>(() => loadPummelAccount());
  const [onboardingDismissed, setOnboardingDismissed] = useState<boolean>(() => {
    try {
      return window.localStorage.getItem(ONBOARDING_STORAGE_KEY) === '1';
    } catch {
      return false;
    }
  });

  // Primary content in Calm Mode: active route workspace inside #main-content.
  const [calmMode, setCalmMode] = useState<boolean>(() => {
    try {
      const stored = window.localStorage.getItem('pycentric_calm_mode');
      if (stored === 'on' || stored === 'true') return true;
      if (stored === 'off' || stored === 'false') return false;
      return window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    } catch {
      return false;
    }
  });

  useEffect(() => {
    const val = calmMode ? 'on' : 'off';
    document.documentElement.dataset.calm = val;
    try {
      window.localStorage.setItem('pycentric_calm_mode', val);
    } catch {
      // Ignore storage errors
    }
  }, [calmMode]);

  const location = useLocation();
  const navigate = useNavigate();
  const { config, runState, startRun, stopRun } = usePummel();
  const { isDark, toggleTheme } = useTheme();
  const chordPrefixRef = useRef<string | null>(null);
  const chordTimerRef = useRef<number | null>(null);

  const breadcrumb = ROUTE_TITLES[location.pathname] ?? ROUTE_TITLES['/'];
  const onlineWorkers = runState.workers.filter((w) => w.status !== 'offline').length;
  const isRunning = runState.status === 'running';

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const isEditable =
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          target.isContentEditable);
      if (isEditable || event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }

      if (event.key === '?') {
        event.preventDefault();
        setShortcutsOpen((prev) => !prev);
        return;
      }

      if (event.shiftKey && event.key.toLowerCase() === 't') {
        event.preventDefault();
        toggleTheme();
        return;
      }

      const lower = event.key.toLowerCase();
      if (chordPrefixRef.current === 'g') {
        chordPrefixRef.current = null;
        if (chordTimerRef.current) window.clearTimeout(chordTimerRef.current);
        if (lower === 'c') navigate('/');
        else if (lower === 'w') navigate('/workspace');
        else if (lower === 'r') navigate('/runs');
        else if (lower === 'a') navigate('/compliance');
        else if (lower === 's') navigate('/settings');
        return;
      }

      if (lower === 'g') {
        chordPrefixRef.current = 'g';
        if (chordTimerRef.current) window.clearTimeout(chordTimerRef.current);
        chordTimerRef.current = window.setTimeout(() => {
          chordPrefixRef.current = null;
        }, 900);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      if (chordTimerRef.current) window.clearTimeout(chordTimerRef.current);
    };
  }, [navigate, toggleTheme]);

  const dismissOnboarding = () => {
    setOnboardingDismissed(true);
    try {
      window.localStorage.setItem(ONBOARDING_STORAGE_KEY, '1');
    } catch {
      // Ignore storage errors
    }
  };

  const renderNavLinks = (onNavigate?: () => void) => (
    <nav aria-label="Primary navigation" className="flex flex-col gap-1 px-3 py-4">
      {NAV_ITEMS.map((item) => {
        const Icon = item.icon;
        return (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === '/'}
            onClick={onNavigate}
            className={({ isActive }) =>
              `group flex items-start gap-3 rounded-lg px-3 py-2.5 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7C3AED] ${
                isActive
                  ? 'bg-[#5B21B6] text-white shadow-xs dark:bg-[#5B21B6] dark:text-white'
                  : 'text-slate-700 hover:bg-violet-50 hover:text-slate-950 dark:text-slate-300 dark:hover:bg-[#161E2E] dark:hover:text-white'
              }`
            }
          >
            {({ isActive }) => (
              <>
                <Icon
                  className={`mt-0.5 h-4 w-4 shrink-0 ${
                    isActive
                      ? 'text-violet-200'
                      : 'text-slate-500 group-hover:text-[#5B21B6] dark:text-slate-400 dark:group-hover:text-violet-400'
                  }`}
                />
                <span className="flex min-w-0 flex-col">
                  <span className="truncate font-semibold whitespace-nowrap">{item.label}</span>
                  <span
                    className={`truncate text-xs ${
                      isActive
                        ? 'text-violet-100/90'
                        : 'text-slate-500 dark:text-slate-400'
                    }`}
                  >
                    {item.description}
                  </span>
                </span>
              </>
            )}
          </NavLink>
        );
      })}
    </nav>
  );

  return (
    <div className="min-h-screen bg-[#F8F7FC] text-slate-900 transition-colors dark:bg-[#0B0F19] dark:text-slate-100 lg:flex">
      {/* Desktop Sidebar */}
      <aside className="hidden lg:sticky lg:top-0 lg:flex lg:h-screen lg:w-64 lg:shrink-0 lg:flex-col lg:border-r lg:border-[#E4E1EE] lg:bg-white dark:lg:border-[#1F2937] dark:lg:bg-[#111827]">
        <div className="flex h-16 items-center justify-between border-b border-[#E4E1EE] px-5 dark:border-[#1F2937]">
          <NavLink
            to="/"
            className="flex items-center gap-2.5 text-base font-bold tracking-tight text-slate-950 whitespace-nowrap shrink-0 dark:text-slate-50"
          >
            <span className="inline-flex h-7 w-7 items-center justify-center rounded-lg bg-[#5B21B6] text-white">
              <Activity className="h-4 w-4" aria-hidden="true" />
            </span>
            <span>Pummel Studio</span>
          </NavLink>
          <span className="rounded border border-violet-200 bg-violet-50 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[#5B21B6] dark:border-violet-800/80 dark:bg-violet-950/60 dark:text-violet-300">
            GA
          </span>
        </div>

        <div className="flex-1 overflow-y-auto">{renderNavLinks()}</div>

        <div className="border-t border-[#E4E1EE] px-5 py-4 text-xs text-slate-600 dark:border-[#1F2937] dark:text-slate-400">
          <div className="font-semibold text-slate-900 dark:text-slate-100">
            Coordinator Topology
          </div>
          <dl className="mt-2 space-y-1.5 font-mono tabular-nums">
            <div className="flex items-center justify-between gap-2">
              <dt className="text-slate-500 dark:text-slate-400">Bind</dt>
              <dd className="truncate text-slate-800 dark:text-slate-200">
                {config.distributed.coordinatorBind}
              </dd>
            </div>
            <div className="flex items-center justify-between gap-2">
              <dt className="text-slate-500 dark:text-slate-400">Workers</dt>
              <dd className="text-slate-800 dark:text-slate-200">
                {onlineWorkers}/{runState.workers.length} online
              </dd>
            </div>
            <div className="flex items-center justify-between gap-2">
              <dt className="text-slate-500 dark:text-slate-400">Control API</dt>
              <dd className="text-slate-800 dark:text-slate-200">
                {config.api.bindAddress}:{config.api.port}
              </dd>
            </div>
          </dl>
        </div>
      </aside>

      {/* Mobile Drawer */}
      {mobileMenuOpen && (
        <div
          className="fixed inset-0 z-50 lg:hidden"
          role="dialog"
          aria-modal="true"
          aria-label="Mobile navigation menu"
        >
          <div
            className="fixed inset-0 bg-slate-950/70"
            onClick={() => setMobileMenuOpen(false)}
          />
          <div className="fixed inset-y-0 left-0 flex w-72 max-w-[85vw] flex-col bg-white shadow-xl dark:bg-[#111827]">
            <div className="flex h-14 items-center justify-between border-b border-[#E4E1EE] px-4 dark:border-[#1F2937]">
              <span className="flex items-center gap-2 text-base font-bold text-slate-950 dark:text-slate-50">
                <Activity className="h-5 w-5 text-[#7C3AED]" aria-hidden="true" />
                Pummel Studio
              </span>
              <button
                type="button"
                onClick={() => setMobileMenuOpen(false)}
                aria-label="Close navigation menu"
                className="inline-flex h-10 w-10 items-center justify-center rounded-lg text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-950 dark:text-slate-300 dark:hover:bg-slate-800 dark:hover:text-white"
              >
                <X className="h-5 w-5" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto">
              {renderNavLinks(() => setMobileMenuOpen(false))}
            </div>
          </div>
        </div>
      )}

      {/* Main Content Shell */}
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="sticky top-0 z-30 flex min-h-14 flex-wrap items-center justify-between gap-1.5 sm:gap-2 border-b border-[#E4E1EE] bg-white/95 px-2 sm:px-3 py-1.5 sm:py-0 backdrop-blur dark:border-[#1F2937] dark:bg-[#111827]/95 lg:min-h-16 lg:gap-3 lg:px-6 min-w-0 max-w-full overflow-x-hidden">
          <div className="flex min-w-0 items-center gap-2">
            <button
              type="button"
              onClick={() => setMobileMenuOpen(true)}
              aria-label="Open navigation menu"
              className="inline-flex h-9 w-9 sm:h-10 sm:w-10 shrink-0 items-center justify-center rounded-lg text-slate-700 transition-colors hover:bg-slate-100 dark:text-slate-200 dark:hover:bg-slate-800 lg:hidden"
            >
              <Menu className="h-5 w-5" />
            </button>
            <div className="hidden min-w-0 items-center gap-2 text-sm 2xl:flex">
              <span className="text-slate-500 dark:text-slate-400 whitespace-nowrap">
                {breadcrumb.section}
              </span>
              <span className="text-slate-300 dark:text-slate-700" aria-hidden="true">
                /
              </span>
              <span className="truncate font-semibold text-slate-950 dark:text-slate-50">
                {breadcrumb.page}
              </span>
            </div>
          </div>

          {/* Center Global Search */}
          <div className="flex min-w-0 flex-1 justify-center max-w-[140px] sm:max-w-xs lg:max-w-sm">
            <GlobalSearch />
          </div>

          {/* Right Controls: Workspace & RBAC Session + Shortcuts + Theme + Run CTA */}
          <div className="flex flex-wrap sm:flex-nowrap shrink-0 items-center gap-1 sm:gap-2 max-w-full">
            <EnterpriseSessionBar />

            <button
              type="button"
              data-testid="account-open-btn"
              onClick={() => setAccountOpen(true)}
              className="inline-flex h-8 sm:h-9 shrink-0 items-center justify-center rounded-lg border border-[#E4E1EE] bg-white px-1.5 sm:px-2.5 text-[11px] sm:text-xs font-semibold text-slate-700 hover:border-violet-400 hover:text-slate-950 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-600 dark:hover:text-white whitespace-nowrap"
            >
              {account ? account.name.split(' ')[0] : 'Account'}
            </button>

            <button
              type="button"
              data-testid="calm-mode-toggle"
              onClick={() => setCalmMode((prev) => !prev)}
              aria-pressed={calmMode}
              aria-label="Toggle Calm Mode"
              title="Calm Mode (reduce motion & saturate)"
              className={`inline-flex h-8 sm:h-9 shrink-0 items-center justify-center rounded-lg border px-2 sm:px-2.5 text-[11px] sm:text-xs font-semibold transition-colors whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7C3AED] ${
                calmMode
                  ? 'border-[#7C3AED] bg-[#7C3AED]/15 text-[#5B21B6] dark:text-violet-300'
                  : 'border-[#E4E1EE] bg-white text-slate-700 hover:border-violet-400 hover:text-slate-950 dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-600 dark:hover:text-white'
              }`}
            >
              {calmMode ? 'Exit Calm' : 'Calm'}
            </button>

            <button
              type="button"
              onClick={() => setShortcutsOpen(true)}
              aria-label="Keyboard shortcuts"
              title="Keyboard shortcuts (?)"
              className="hidden h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-[#E4E1EE] bg-white text-slate-700 transition-colors hover:border-violet-400 hover:text-slate-950 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7C3AED] dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-600 dark:hover:text-white md:inline-flex"
            >
              <Keyboard className="h-4 w-4" aria-hidden="true" />
            </button>

            <button
              type="button"
              data-testid="theme-toggle"
              onClick={toggleTheme}
              aria-label={isDark ? 'Switch to Daylight Ivory theme' : 'Switch to Obsidian Dark theme'}
              title={isDark ? 'Switch to Daylight Ivory (Shift+T)' : 'Switch to Obsidian Dark (Shift+T)'}
              className="inline-flex h-8 w-8 sm:h-9 sm:w-9 shrink-0 items-center justify-center rounded-lg border border-[#E4E1EE] bg-white text-slate-700 transition-colors hover:border-violet-400 hover:text-slate-950 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7C3AED] dark:border-[#1F2937] dark:bg-[#111827] dark:text-slate-200 dark:hover:border-violet-600 dark:hover:text-white"
            >
              {isDark ? (
                <Sun className="h-4 w-4 text-amber-400" aria-hidden="true" />
              ) : (
                <Moon className="h-4 w-4" aria-hidden="true" />
              )}
            </button>

            {isRunning ? (
              <button
                type="button"
                onClick={stopRun}
                aria-label="Stop Load Test"
                className="inline-flex h-9 items-center gap-2 rounded-lg bg-red-600 px-3.5 text-xs font-semibold text-white transition-colors hover:bg-red-700 whitespace-nowrap shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
              >
                <Square className="h-3.5 w-3.5 fill-current" aria-hidden="true" />
                <span className="hidden sm:inline">Stop Run</span>
              </button>
            ) : (
              <button
                type="button"
                onClick={startRun}
                aria-label="Start Load Test"
                className="inline-flex h-9 items-center gap-2 rounded-lg bg-[#5B21B6] px-3.5 text-xs font-semibold text-white transition-colors hover:bg-[#7C3AED] whitespace-nowrap shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7C3AED]"
              >
                <Play className="h-3.5 w-3.5 fill-current" aria-hidden="true" />
                <span className="hidden sm:inline">Start Load Test</span>
              </button>
            )}
          </div>
        </header>

        <main id="main-content" tabIndex={-1} className="mx-auto w-[94%] max-w-[1840px] flex-1 px-4 py-6 lg:px-8 lg:py-7">
          {!onboardingDismissed && (
            <div className="mb-6 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-violet-200 bg-violet-50/70 px-4 py-3 text-xs dark:border-violet-900/70 dark:bg-violet-950/30">
              <div className="flex flex-wrap items-center gap-2">
                <span className="rounded bg-[#5B21B6] px-2 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-wide text-white">
                  Quick Start
                </span>
                <span className="text-slate-800 dark:text-slate-200">
                  1. Select a workspace above, 2. Validate your YAML scenario in Scenario Builder, 3. Launch a distributed test and compare p95/p99 regressions in Run History. Press <kbd className="rounded border border-violet-300 bg-white px-1 font-mono text-[10px] dark:border-violet-700 dark:bg-[#0B0F19]">?</kbd> for shortcuts.
                </span>
              </div>
              <button
                type="button"
                onClick={dismissOnboarding}
                aria-label="Dismiss quick start banner"
                className="rounded-md px-2 py-1 text-[11px] font-semibold text-[#5B21B6] transition-colors hover:bg-violet-100 dark:text-violet-300 dark:hover:bg-violet-900/50"
              >
                Dismiss
              </button>
            </div>
          )}
          {children}
        </main>
      </div>

      <KeyboardShortcutsModal open={shortcutsOpen} onClose={() => setShortcutsOpen(false)} />
      <AccountModal
        open={accountOpen}
        account={account}
        onClose={() => setAccountOpen(false)}
        onAccountChange={setAccount}
      />
    </div>
  );
}
