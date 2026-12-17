import React, { useState } from 'react';
import {
  Activity,
  ArrowDown,
  ArrowUp,
  ChevronLeft,
  ChevronRight,
  FileCode2,
  Globe2,
  Languages,
  LayoutDashboard,
  ListFilter,
  LogOut,
  Menu,
  Monitor,
  Moon,
  RefreshCw,
  ScrollText,
  Settings,
  ShieldCheck,
  Sliders,
  Sun,
  X,
} from 'lucide-react';
import { useI18n } from '../context/I18nContext';
import { useTheme } from '../context/ThemeContext';
import { useLive } from '../context/LiveContext';
import { useToast } from '../context/ToastContext';
import { api } from '../lib/api';
import { formatSpeed } from '../lib/format';
import { BrandLogo } from './BrandLogo';

export type PageKey =
  | 'dashboard'
  | 'proxies'
  | 'profiles'
  | 'overrides'
  | 'mitm'
  | 'connections'
  | 'rules'
  | 'logs'
  | 'settings';

interface LayoutProps {
  page: PageKey;
  onNavigate: (page: PageKey) => void;
  authEnabled: boolean;
  onLogout: () => void;
  children: React.ReactNode;
}

export function Layout({ page, onNavigate, authEnabled, onLogout, children }: LayoutProps) {
  const { t, lang, toggle } = useI18n();
  const { mode, cycle } = useTheme();
  const { coreStatus, currentUp, currentDown, refreshCore } = useLive();
  const toast = useToast();

  const [collapsed, setCollapsed] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);
  const [reloading, setReloading] = useState(false);

  const navItems: { key: PageKey; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
    { key: 'dashboard', label: t.nav.dashboard, icon: LayoutDashboard },
    { key: 'proxies', label: t.nav.proxies, icon: Globe2 },
    { key: 'profiles', label: t.nav.profiles, icon: FileCode2 },
    { key: 'overrides', label: t.nav.overrides, icon: Sliders },
    { key: 'mitm', label: t.nav.mitm, icon: ShieldCheck },
    { key: 'connections', label: t.nav.connections, icon: Activity },
    { key: 'rules', label: t.nav.rules, icon: ListFilter },
    { key: 'logs', label: t.nav.logs, icon: ScrollText },
    { key: 'settings', label: t.nav.settings, icon: Settings },
  ];

  const currentNav = navItems.find((n) => n.key === page) ?? navItems[0];

  const handleQuickReload = async () => {
    setReloading(true);
    try {
      await api.coreReload();
      await refreshCore();
      toast.success(t.dashboard.reload);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Reload failed');
    } finally {
      setReloading(false);
    }
  };

  const renderNavList = (isCollapsed: boolean, onSelect?: () => void) => (
    <nav className="flex-1 px-3 py-2 space-y-1 overflow-y-auto" aria-label="Primary navigation">
      {navItems.map((item) => {
        const Icon = item.icon;
        const active = page === item.key;
        return (
          <button
            key={item.key}
            type="button"
            onClick={() => {
              onNavigate(item.key);
              onSelect?.();
            }}
            title={isCollapsed ? item.label : undefined}
            className={`w-full flex items-center gap-3 rounded-2xl px-3.5 py-2.5 text-sm font-medium transition-all duration-150 ${
              active
                ? 'bg-[var(--accent-soft)] text-[var(--accent-text)]'
                : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tonal)] hover:text-[var(--text-primary)]'
            } ${isCollapsed ? 'justify-center px-0' : ''}`}
          >
            <Icon className="w-[18px] h-[18px] shrink-0" />
            {!isCollapsed && <span className="truncate">{item.label}</span>}
          </button>
        );
      })}
    </nav>
  );

  return (
    <div className="min-h-screen flex bg-[var(--bg-canvas)] text-[var(--text-primary)]">
      {/* Desktop Sidebar */}
      <aside
        className={`hidden lg:flex flex-col shrink-0 sticky top-0 h-screen border-r border-[var(--border-subtle)] bg-[var(--bg-surface)] transition-[width] duration-200 ${
          collapsed ? 'w-[78px]' : 'w-[244px]'
        }`}
      >
        <div className={`h-16 px-4 flex items-center gap-3 ${collapsed ? 'justify-center px-0' : ''}`}>
          <BrandLogo className="w-9 h-9 shrink-0 rounded-xl shadow-sm shadow-indigo-500/15" />
          {!collapsed && (
            <div className="min-w-0">
              <div className="font-bold text-base tracking-tight leading-tight">Concord</div>
              <div className="text-[11px] text-[var(--text-muted)] truncate">{t.app.subtitle}</div>
            </div>
          )}
        </div>

        {renderNavList(collapsed)}

        <div className="p-3 border-t border-[var(--border-subtle)] space-y-2">
          <div
            className={`fl-tonal px-3 py-2 flex items-center gap-2.5 ${
              collapsed ? 'justify-center px-0' : ''
            }`}
          >
            <span
              className={`w-2.5 h-2.5 rounded-full shrink-0 ${
                coreStatus?.running
                  ? 'bg-emerald-500 shadow-[0_0_8px_rgba(16,185,129,0.65)]'
                  : 'bg-rose-500'
              }`}
            />
            {!collapsed && (
              <div className="min-w-0 flex-1">
                <div className="text-xs font-semibold truncate">
                  {coreStatus?.running ? t.app.running : t.app.stopped}
                </div>
                <div className="text-[11px] font-mono text-[var(--text-muted)] truncate">
                  {coreStatus?.concordVersion || 'concord'}
                </div>
              </div>
            )}
          </div>
          <button
            type="button"
            onClick={() => setCollapsed((c) => !c)}
            className="w-full flex items-center justify-center py-1.5 rounded-xl text-[var(--text-muted)] hover:bg-[var(--bg-tonal)] hover:text-[var(--text-primary)] transition-colors"
            aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          >
            {collapsed ? <ChevronRight className="w-4 h-4" /> : <ChevronLeft className="w-4 h-4" />}
          </button>
        </div>
      </aside>

      {/* Mobile Drawer */}
      {mobileOpen && (
        <div
          className="fixed inset-0 z-50 lg:hidden bg-slate-950/50 backdrop-blur-xs flex"
          onMouseDown={(e) => {
            if (e.target === e.currentTarget) setMobileOpen(false);
          }}
        >
          <div className="w-72 max-w-[82vw] h-full bg-[var(--bg-surface)] flex flex-col shadow-2xl">
            <div className="h-16 px-4 flex items-center justify-between border-b border-[var(--border-subtle)]">
              <div className="flex items-center gap-2.5">
                <BrandLogo className="w-8 h-8 rounded-xl" />
                <span className="font-bold text-base">Concord</span>
              </div>
              <button
                type="button"
                onClick={() => setMobileOpen(false)}
                className="p-2 rounded-xl text-[var(--text-muted)] hover:bg-[var(--bg-tonal)]"
                aria-label="Close menu"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
            {renderNavList(false, () => setMobileOpen(false))}
          </div>
        </div>
      )}

      {/* Main Content */}
      <div className="flex-1 min-w-0 flex flex-col pb-16 lg:pb-0">
        {/* Top Frosted Status Bar */}
        <header className="sticky top-0 z-30 h-16 fl-glass px-4 lg:px-7 flex items-center justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <button
              type="button"
              onClick={() => setMobileOpen(true)}
              className="lg:hidden p-2 rounded-xl hover:bg-[var(--bg-tonal)] text-[var(--text-secondary)]"
              aria-label="Open navigation menu"
            >
              <Menu className="w-5 h-5" />
            </button>
            <h1 className="text-lg font-bold tracking-tight truncate">{currentNav.label}</h1>
          </div>

          <div className="flex items-center gap-2 sm:gap-2.5">
            {/* Live Throughput Pill */}
            <div className="hidden md:flex items-center gap-3 px-3.5 py-1.5 rounded-full bg-[var(--bg-tonal)] border border-[var(--border-subtle)] text-xs font-mono tabular-nums">
              <span className="inline-flex items-center gap-1 text-emerald-600 dark:text-emerald-400">
                <ArrowUp className="w-3.5 h-3.5" />
                {formatSpeed(currentUp)}
              </span>
              <span className="w-px h-3 bg-[var(--border-strong)]" />
              <span className="inline-flex items-center gap-1 text-[var(--accent-text)]">
                <ArrowDown className="w-3.5 h-3.5" />
                {formatSpeed(currentDown)}
              </span>
            </div>

            <button
              type="button"
              onClick={handleQuickReload}
              disabled={reloading}
              title={t.dashboard.reload}
              aria-label={t.dashboard.reload}
              className="p-2 rounded-xl bg-[var(--bg-tonal)] hover:bg-[var(--bg-tonal-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors"
            >
              <RefreshCw className={`w-4 h-4 ${reloading ? 'animate-spin' : ''}`} />
            </button>

            <button
              type="button"
              onClick={toggle}
              title="Switch Language"
              aria-label="Switch Language"
              className="px-2.5 py-1.5 rounded-xl bg-[var(--bg-tonal)] hover:bg-[var(--bg-tonal-hover)] text-xs font-semibold text-[var(--text-secondary)] hover:text-[var(--text-primary)] inline-flex items-center gap-1.5 transition-colors"
            >
              <Languages className="w-3.5 h-3.5" />
              <span>{lang === 'zh' ? 'EN' : '中'}</span>
            </button>

            <button
              type="button"
              onClick={cycle}
              title={
                mode === 'light'
                  ? t.app.themeLight
                  : mode === 'dark'
                    ? t.app.themeDark
                    : t.app.themeSystem
              }
              aria-label="Switch Theme"
              className="p-2 rounded-xl bg-[var(--bg-tonal)] hover:bg-[var(--bg-tonal-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors"
            >
              {mode === 'light' ? (
                <Sun className="w-4 h-4" />
              ) : mode === 'dark' ? (
                <Moon className="w-4 h-4" />
              ) : (
                <Monitor className="w-4 h-4" />
              )}
            </button>

            {authEnabled && (
              <button
                type="button"
                onClick={onLogout}
                title={t.app.logout}
                aria-label={t.app.logout}
                className="p-2 rounded-xl bg-[var(--bg-tonal)] hover:bg-rose-500/15 text-[var(--text-secondary)] hover:text-rose-500 transition-colors"
              >
                <LogOut className="w-4 h-4" />
              </button>
            )}
          </div>
        </header>

        <main className="flex-1 p-4 lg:p-7 max-w-[1440px] w-full mx-auto">{children}</main>
      </div>

      {/* Mobile Bottom Nav */}
      <nav
        className="lg:hidden fixed bottom-0 inset-x-0 z-30 h-16 fl-glass border-t border-[var(--border-subtle)] border-b-0 flex items-center justify-around px-2"
        aria-label="Mobile quick navigation"
      >
        {(['dashboard', 'proxies', 'profiles', 'connections', 'settings'] as PageKey[]).map((key) => {
          const item = navItems.find((n) => n.key === key)!;
          const Icon = item.icon;
          const active = page === key;
          return (
            <button
              key={key}
              type="button"
              onClick={() => onNavigate(key)}
              className={`flex flex-col items-center justify-center gap-0.5 px-3 py-1.5 rounded-xl text-[11px] font-medium ${
                active ? 'text-[var(--accent-text)]' : 'text-[var(--text-muted)]'
              }`}
            >
              <Icon className="w-5 h-5" />
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>
    </div>
  );
}
