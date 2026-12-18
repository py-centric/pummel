import React, { useEffect, useState } from 'react';
import { ShieldCheck, Trash2, UserCheck, UserPlus, X } from 'lucide-react';

export interface PummelAccount {
  id: string;
  name: string;
  email: string;
  team: string;
  role: string;
  consentPopia: boolean;
  createdAt: string;
  updatedAt: string;
}

const STORAGE_KEY = 'pummel_operator_account_v1';

export function loadPummelAccount(): PummelAccount | null {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as PummelAccount;
    return parsed && parsed.email ? parsed : null;
  } catch {
    return null;
  }
}

function savePummelAccount(acc: PummelAccount | null): void {
  try {
    if (acc) window.localStorage.setItem(STORAGE_KEY, JSON.stringify(acc));
    else window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Ignore storage errors
  }
}

interface AccountModalProps {
  open: boolean;
  account: PummelAccount | null;
  onClose: () => void;
  onAccountChange: (acc: PummelAccount | null) => void;
}

export function AccountModal({ open, account, onClose, onAccountChange }: AccountModalProps) {
  const [tab, setTab] = useState<'signup' | 'profile' | 'delete'>(account ? 'profile' : 'signup');
  const [name, setName] = useState(account?.name ?? '');
  const [email, setEmail] = useState(account?.email ?? '');
  const [team, setTeam] = useState(account?.team ?? 'Platform SRE');
  const [role, setRole] = useState(account?.role ?? 'Operator');
  const [consentPopia, setConsentPopia] = useState(account?.consentPopia ?? false);
  const [confirmDelete, setConfirmDelete] = useState('');
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setTab(account ? 'profile' : 'signup');
    setName(account?.name ?? '');
    setEmail(account?.email ?? '');
    setTeam(account?.team ?? 'Platform SRE');
    setRole(account?.role ?? 'Operator');
    setConsentPopia(account?.consentPopia ?? false);
    setConfirmDelete('');
    setStatusMsg(null);
    setErrorMsg(null);
  }, [open, account]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') onClose(); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  if (!open) return null;

  const handleSignup = (e: React.FormEvent) => {
    e.preventDefault();
    setErrorMsg(null);
    if (!name.trim() || !email.includes('@')) {
      setErrorMsg('Enter a valid operator name and email address.');
      return;
    }
    if (!consentPopia) {
      setErrorMsg('Confirm POPIA local storage consent to continue.');
      return;
    }
    const now = new Date().toISOString();
    const created: PummelAccount = {
      id: `pml-${Date.now()}`,
      name: name.trim(),
      email: email.trim().toLowerCase(),
      team: team.trim() || 'Platform SRE',
      role,
      consentPopia: true,
      createdAt: now,
      updatedAt: now,
    };
    savePummelAccount(created);
    onAccountChange(created);
    setTab('profile');
    setStatusMsg('Operator account created and persisted.');
  };

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    if (!account) return;
    setErrorMsg(null);
    if (!name.trim() || !email.includes('@')) {
      setErrorMsg('Valid operator name and email are required.');
      return;
    }
    const updated: PummelAccount = {
      ...account,
      name: name.trim(),
      email: email.trim().toLowerCase(),
      team: team.trim() || 'Platform SRE',
      role,
      updatedAt: new Date().toISOString(),
    };
    savePummelAccount(updated);
    onAccountChange(updated);
    setStatusMsg('Operator profile updated.');
  };

  const handleDelete = (e: React.FormEvent) => {
    e.preventDefault();
    if (confirmDelete.trim() !== 'DELETE') {
      setErrorMsg('Type DELETE to confirm account deletion.');
      return;
    }
    savePummelAccount(null);
    onAccountChange(null);
    setConfirmDelete('');
    setName('');
    setEmail('');
    setConsentPopia(false);
    setTab('signup');
    setErrorMsg(null);
    setStatusMsg('Operator account deleted under POPIA Section 24.');
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/70 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="pummel-account-title"
      data-testid="account-modal"
    >
      <div className="w-full max-w-md rounded-2xl border border-[#E4E1EE] bg-white p-5 text-slate-900 shadow-2xl dark:border-[#334155] dark:bg-[#111827] dark:text-slate-100">
        <div className="mb-4 flex items-center justify-between gap-2">
          <div>
            <h2 id="pummel-account-title" className="text-base font-bold">
              {account ? 'Operator Account' : 'Create Operator Account'}
            </h2>
            <p className="text-xs text-slate-600 dark:text-slate-400">
              Pummel Studio local profile and POPIA controls
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close account modal"
            className="rounded-lg border border-[#E4E1EE] p-1.5 text-slate-700 hover:bg-slate-100 dark:border-[#334155] dark:text-slate-200 dark:hover:bg-slate-800 cursor-pointer"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </div>

        <div className="mb-4 flex gap-1 rounded-lg bg-slate-100 p-1 dark:bg-slate-900" role="tablist">
          {!account ? (
            <button type="button" role="tab" aria-selected={tab === 'signup'} onClick={() => setTab('signup')}
              className="flex-1 inline-flex items-center justify-center gap-1.5 rounded-md bg-[#5B21B6] px-3 py-1.5 text-xs font-semibold text-white cursor-pointer">
              <UserPlus className="h-3.5 w-3.5" aria-hidden="true" /> Sign Up
            </button>
          ) : (
            <>
              <button type="button" role="tab" aria-selected={tab === 'profile'} onClick={() => setTab('profile')}
                className={`flex-1 inline-flex items-center justify-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-semibold cursor-pointer ${tab === 'profile' ? 'bg-[#5B21B6] text-white' : 'text-slate-700 dark:text-slate-300'}`}>
                <UserCheck className="h-3.5 w-3.5" aria-hidden="true" /> Profile
              </button>
              <button type="button" role="tab" aria-selected={tab === 'delete'} onClick={() => setTab('delete')}
                className={`flex-1 inline-flex items-center justify-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-semibold cursor-pointer ${tab === 'delete' ? 'bg-rose-600 text-white' : 'text-rose-700 dark:text-rose-300'}`}>
                <Trash2 className="h-3.5 w-3.5" aria-hidden="true" /> Delete
              </button>
            </>
          )}
        </div>

        {statusMsg && <div className="mb-3 rounded-lg border border-emerald-500/40 bg-emerald-500/10 px-3 py-2 text-xs text-emerald-800 dark:text-emerald-200" role="status">{statusMsg}</div>}
        {errorMsg && <div className="mb-3 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-800 dark:text-rose-200" role="alert">{errorMsg}</div>}

        {(tab === 'signup' || tab === 'profile') && (
          <form onSubmit={tab === 'signup' ? handleSignup : handleSave} className="space-y-3">
            <div>
              <label htmlFor="pml-acc-name" className="mb-1 block text-xs font-medium">Operator Name</label>
              <input id="pml-acc-name" type="text" required value={name} onChange={(e) => setName(e.target.value)}
                className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100" />
            </div>
            <div>
              <label htmlFor="pml-acc-email" className="mb-1 block text-xs font-medium">Email</label>
              <input id="pml-acc-email" type="email" required value={email} onChange={(e) => setEmail(e.target.value)}
                className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100" />
            </div>
            <div className="grid grid-cols-2 gap-2">
              <div>
                <label htmlFor="pml-acc-team" className="mb-1 block text-xs font-medium">Team</label>
                <input id="pml-acc-team" type="text" value={team} onChange={(e) => setTeam(e.target.value)}
                  className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100" />
              </div>
              <div>
                <label htmlFor="pml-acc-role" className="mb-1 block text-xs font-medium">Role</label>
                <select id="pml-acc-role" value={role} onChange={(e) => setRole(e.target.value)}
                  className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100">
                  <option value="Operator">Operator</option>
                  <option value="Reviewer">Reviewer</option>
                  <option value="Admin">Admin</option>
                </select>
              </div>
            </div>
            {tab === 'signup' && (
              <label className="flex items-start gap-2 text-xs cursor-pointer">
                <input type="checkbox" checked={consentPopia} onChange={(e) => setConsentPopia(e.target.checked)} className="mt-0.5 h-4 w-4 accent-[#5B21B6]" />
                <span>I consent to storing this operator profile locally under POPIA Act 4 of 2013.</span>
              </label>
            )}
            <div className="flex justify-end gap-2 pt-2">
              <button type="submit" className="inline-flex items-center gap-1.5 rounded-lg bg-[#5B21B6] px-4 py-2 text-xs font-semibold text-white hover:bg-[#4C1D95] cursor-pointer">
                <ShieldCheck className="h-3.5 w-3.5" aria-hidden="true" />
                {tab === 'signup' ? 'Create Account' : 'Save Profile'}
              </button>
            </div>
          </form>
        )}

        {tab === 'delete' && account && (
          <form onSubmit={handleDelete} className="space-y-3">
            <div className="rounded-lg border border-rose-500/40 bg-rose-500/10 p-3 text-xs text-rose-800 dark:text-rose-200">
              POPIA Section 24 Erasure: Permanently delete <strong>{account.email}</strong> from local browser storage.
            </div>
            <div>
              <label htmlFor="pml-acc-del" className="mb-1 block text-xs font-medium">Type DELETE to confirm</label>
              <input id="pml-acc-del" type="text" value={confirmDelete} onChange={(e) => setConfirmDelete(e.target.value)} placeholder="DELETE"
                className="w-full rounded-lg border border-rose-400 bg-white px-3 py-2 text-sm text-slate-900 dark:bg-slate-950 dark:text-slate-100" />
            </div>
            <div className="flex justify-end gap-2">
              <button type="button" onClick={() => setTab('profile')} className="rounded-lg border border-slate-300 px-3 py-2 text-xs font-semibold dark:border-slate-700 cursor-pointer">Cancel</button>
              <button type="submit" disabled={confirmDelete.trim() !== 'DELETE'} className="rounded-lg bg-rose-600 px-4 py-2 text-xs font-semibold text-white disabled:opacity-40 cursor-pointer">Delete Account</button>
            </div>
          </form>
        )}
      </div>
    </div>
  );
}
