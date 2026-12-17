import { useCallback, useEffect, useState } from 'react';
import { api, setUnauthorizedHandler } from './lib/api';
import type { AuthStatus } from './types/api';
import { ThemeProvider } from './context/ThemeContext';
import { I18nProvider } from './context/I18nContext';
import { ToastProvider } from './context/ToastContext';
import { LiveProvider } from './context/LiveContext';
import { LoginView } from './components/LoginView';
import { Layout, type PageKey } from './components/Layout';
import { DashboardPage } from './pages/DashboardPage';
import { ProxiesPage } from './pages/ProxiesPage';
import { ProfilesPage } from './pages/ProfilesPage';
import { OverridesPage } from './pages/OverridesPage';
import { MitmPage } from './pages/MitmPage';
import { ConnectionsPage } from './pages/ConnectionsPage';
import { RulesPage } from './pages/RulesPage';
import { LogsPage } from './pages/LogsPage';
import { SettingsPage } from './pages/SettingsPage';

function AppShell() {
  const [auth, setAuth] = useState<AuthStatus | null>(null);
  const [page, setPage] = useState<PageKey>('dashboard');

  const checkAuth = useCallback(async () => {
    try {
      const st = await api.authStatus();
      setAuth(st);
    } catch {
      setAuth({ authEnabled: true, authenticated: false, fromEnv: false });
    }
  }, []);

  useEffect(() => {
    checkAuth();
    setUnauthorizedHandler(() => {
      setAuth((prev) => (prev ? { ...prev, authenticated: false } : prev));
    });
  }, [checkAuth]);

  const handleLogout = async () => {
    await api.logout().catch(() => undefined);
    setAuth((prev) => (prev ? { ...prev, authenticated: false } : prev));
  };

  if (!auth) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-[var(--bg-canvas)] text-[var(--text-muted)] text-sm">
        Loading Concord…
      </div>
    );
  }

  if (auth.authEnabled && !auth.authenticated) {
    return <LoginView onSuccess={checkAuth} />;
  }

  return (
    <LiveProvider enabled={true}>
      <Layout
        page={page}
        onNavigate={setPage}
        authEnabled={auth.authEnabled}
        onLogout={handleLogout}
      >
        {page === 'dashboard' && <DashboardPage onNavigate={setPage} />}
        {page === 'proxies' && <ProxiesPage />}
        {page === 'profiles' && <ProfilesPage />}
        {page === 'overrides' && <OverridesPage />}
        {page === 'mitm' && <MitmPage />}
        {page === 'connections' && <ConnectionsPage />}
        {page === 'rules' && <RulesPage />}
        {page === 'logs' && <LogsPage />}
        {page === 'settings' && (
          <SettingsPage authEnabled={auth.authEnabled} fromEnv={auth.fromEnv} />
        )}
      </Layout>
    </LiveProvider>
  );
}

export default function App() {
  return (
    <ThemeProvider>
      <I18nProvider>
        <ToastProvider>
          <AppShell />
        </ToastProvider>
      </I18nProvider>
    </ThemeProvider>
  );
}
