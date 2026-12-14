import React, { useEffect } from 'react';
import { Keyboard, X } from 'lucide-react';

interface ShortcutRow {
  keys: string[];
  label: string;
  category: 'Navigation' | 'Control Plane' | 'Interface';
}

const SHORTCUTS: ShortcutRow[] = [
  { keys: ['G', 'C'], label: 'Go to Live Execution & Cluster Dashboard', category: 'Navigation' },
  { keys: ['G', 'W'], label: 'Go to Scenario Builder & YAML Workspace', category: 'Navigation' },
  { keys: ['G', 'R'], label: 'Go to Run History & Comparison', category: 'Navigation' },
  { keys: ['G', 'A'], label: 'Go to Compliance & SLA Audit', category: 'Navigation' },
  { keys: ['G', 'S'], label: 'Go to Enterprise Settings & Diagnostics', category: 'Navigation' },
  { keys: ['Ctrl', 'K'], label: 'Open Global Command & Search Palette', category: 'Control Plane' },
  { keys: ['Shift', 'T'], label: 'Toggle Obsidian Dark / Daylight Ivory Theme', category: 'Interface' },
  { keys: ['?'], label: 'Open Keyboard Shortcuts Reference', category: 'Interface' },
  { keys: ['Esc'], label: 'Close Active Modal or Drawer', category: 'Interface' },
];

export function KeyboardShortcutsModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/70 p-4 backdrop-blur-xs"
      role="dialog"
      aria-modal="true"
      aria-labelledby="keyboard-shortcuts-title"
      onClick={onClose}
    >
      <div
        className="w-full max-w-lg rounded-xl border border-[#E4E1EE] bg-white shadow-2xl dark:border-[#1F2937] dark:bg-[#111827]"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between border-b border-[#E4E1EE] px-5 py-4 dark:border-[#1F2937]">
          <div className="flex items-center gap-2.5">
            <span className="inline-flex h-8 w-8 items-center justify-center rounded-lg bg-violet-100 text-[#5B21B6] dark:bg-violet-950/80 dark:text-violet-300">
              <Keyboard className="h-4 w-4" aria-hidden="true" />
            </span>
            <div>
              <h2
                id="keyboard-shortcuts-title"
                className="text-sm font-semibold text-slate-950 dark:text-slate-50"
              >
                Keyboard Shortcuts
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400">
                Rapid operator navigation across Pummel Studio
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close keyboard shortcuts"
            className="inline-flex h-8 w-8 items-center justify-center rounded-lg text-slate-500 transition-colors hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="divide-y divide-[#E4E1EE] px-5 py-3 dark:divide-[#1F2937]">
          {SHORTCUTS.map((row) => (
            <div
              key={row.label}
              className="flex items-center justify-between gap-4 py-2.5 text-xs"
            >
              <div>
                <div className="font-medium text-slate-900 dark:text-slate-100">{row.label}</div>
                <div className="text-[11px] text-slate-500 dark:text-slate-400">{row.category}</div>
              </div>
              <div className="flex shrink-0 items-center gap-1">
                {row.keys.map((keyCap, idx) => (
                  <React.Fragment key={keyCap}>
                    {idx > 0 && (
                      <span className="text-[10px] text-slate-400 dark:text-slate-500">+</span>
                    )}
                    <kbd className="inline-flex min-w-6 items-center justify-center rounded border border-slate-300 bg-slate-100 px-1.5 py-0.5 font-mono text-[11px] font-semibold text-slate-800 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                      {keyCap}
                    </kbd>
                  </React.Fragment>
                ))}
              </div>
            </div>
          ))}
        </div>

        <div className="flex items-center justify-between border-t border-[#E4E1EE] bg-[#F8F7FC] px-5 py-3 text-[11px] text-slate-500 rounded-b-xl dark:border-[#1F2937] dark:bg-[#0B0F19] dark:text-slate-400">
          <span>Shortcuts pause automatically while typing in inputs or YAML editors.</span>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md bg-[#5B21B6] px-3 py-1 font-semibold text-white transition-colors hover:bg-[#7C3AED]"
          >
            Done
          </button>
        </div>
      </div>
    </div>
  );
}
