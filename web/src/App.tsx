/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

import { HashRouter, Navigate, Route, Routes } from 'react-router-dom';
import { ThemeProvider } from './context/ThemeContext';
import { PummelProvider } from './context/PummelContext';
import { LayoutShell } from './components/LayoutShell';
import { ClusterOverviewPage } from './pages/ClusterOverviewPage';
import { WorkspacePage } from './pages/WorkspacePage';
import { RunHistoryPage } from './pages/RunHistoryPage';
import { CompliancePage } from './pages/CompliancePage';
import { SettingsPage } from './pages/SettingsPage';

export default function App() {
  return (
    <ThemeProvider>
      <HashRouter>
        <a href="#main-content" className="skip-link">Skip to main content</a>
        <PummelProvider>
          <LayoutShell>
            <Routes>
              <Route path="/" element={<ClusterOverviewPage />} />
              <Route path="/workspace" element={<WorkspacePage />} />
              <Route path="/runs" element={<RunHistoryPage />} />
              <Route path="/compliance" element={<CompliancePage />} />
              <Route path="/settings" element={<SettingsPage />} />
              <Route path="*" element={<Navigate to="/" replace />} />
            </Routes>
          </LayoutShell>
        </PummelProvider>
      </HashRouter>
    </ThemeProvider>
  );
}
