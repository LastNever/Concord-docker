import { useState } from 'react';
import {
  Activity,
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  Clock,
  Cpu,
  FileCode2,
  ListFilter,
  Network,
  Play,
  RefreshCw,
  RotateCw,
  Router,
  Square,
} from 'lucide-react';
import { useLive } from '../context/LiveContext';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { api } from '../lib/api';
import { formatBytes, formatSpeed, formatUptime } from '../lib/format';
import { Badge, Button, Card, SegmentedControl } from '../components/ui';
import { TrafficChart } from '../components/TrafficChart';
import { CheckReportModal } from '../components/CheckReportModal';
import type { PageKey } from '../components/Layout';

export function DashboardPage({ onNavigate }: { onNavigate: (page: PageKey) => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const {
    coreStatus,
    clashConfigs,
    traffic,
    currentUp,
    currentDown,
    memoryBytes,
    connectionCount,
    rulesCount,
    uploadTotal,
    downloadTotal,
    refreshCore,
  } = useLive();

  const [busy, setBusy] = useState<string | null>(null);
  const [checkOpen, setCheckOpen] = useState(false);

  const warningCount = coreStatus?.lastCheck?.warnings?.filter((w) => w.level === 'warning').length ?? 0;

  const runAction = async (key: string, fn: () => Promise<unknown>, okMsg: string) => {
    setBusy(key);
    try {
      await fn();
      await refreshCore();
      toast.success(okMsg);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Operation failed');
    } finally {
      setBusy(null);
    }
  };

  const handleModeChange = async (mode: 'rule' | 'global' | 'direct') => {
    await runAction(
      'mode',
      () => api.clashPatchConfigs({ mode }),
      `${t.dashboard.modeTitle}: ${mode.toUpperCase()}`,
    );
  };

  const handleApplyPreset = async (preset: 'lan-proxy' | 'gateway') => {
    await runAction(
      preset,
      () => api.applyPreset(preset),
      t.overrides.presetApplied,
    );
  };

  const currentMode = (clashConfigs?.mode?.toLowerCase() || 'rule') as 'rule' | 'global' | 'direct';
  const tunUnavailable = coreStatus !== null && coreStatus.tunCapable === false;

  return (
    <div className="space-y-5">
      {/* Row 1: Core Hero + Outbound Mode */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-5">
        <Card className="xl:col-span-2 flex flex-col justify-between gap-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div className="space-y-1.5">
              <div className="flex items-center gap-2.5">
                <span
                  className={`w-3 h-3 rounded-full ${
                    coreStatus?.running
                      ? 'bg-emerald-500 shadow-[0_0_10px_rgba(16,185,129,0.65)]'
                      : 'bg-rose-500'
                  }`}
                />
                <h2 className="text-lg font-bold tracking-tight">{t.dashboard.coreTitle}</h2>
                <Badge tone={coreStatus?.running ? 'success' : 'danger'}>
                  {coreStatus?.running ? t.app.running : t.app.stopped}
                </Badge>
              </div>
              <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-[var(--text-muted)] font-mono">
                <span>Concord {coreStatus?.concordVersion || '—'}</span>
                <span>PID {coreStatus?.pid || '—'}</span>
                <span>{coreStatus?.platform || 'linux'}</span>
                {clashConfigs?.['mixed-port'] ? (
                  <span>Mixed :{clashConfigs['mixed-port']}</span>
                ) : null}
                {clashConfigs?.tun?.enable ? (
                  <Badge tone="accent">TUN {clashConfigs.tun.device || 'on'}</Badge>
                ) : null}
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              {coreStatus?.running ? (
                <>
                  <Button
                    variant="secondary"
                    size="sm"
                    disabled={busy !== null}
                    onClick={() => runAction('reload', () => api.coreReload(), t.dashboard.reload)}
                  >
                    <RefreshCw className={`w-3.5 h-3.5 ${busy === 'reload' ? 'animate-spin' : ''}`} />
                    {t.dashboard.reload}
                  </Button>
                  <Button
                    variant="secondary"
                    size="sm"
                    disabled={busy !== null}
                    onClick={() => runAction('restart', () => api.coreRestart(), t.dashboard.restart)}
                  >
                    <RotateCw className={`w-3.5 h-3.5 ${busy === 'restart' ? 'animate-spin' : ''}`} />
                    {t.dashboard.restart}
                  </Button>
                  <Button
                    variant="danger"
                    size="sm"
                    disabled={busy !== null}
                    onClick={() => runAction('stop', () => api.coreStop(), t.dashboard.stop)}
                  >
                    <Square className="w-3.5 h-3.5" />
                    {t.dashboard.stop}
                  </Button>
                </>
              ) : (
                <Button
                  variant="primary"
                  size="sm"
                  disabled={busy !== null}
                  onClick={() => runAction('start', () => api.coreStart(), t.dashboard.start)}
                >
                  <Play className="w-3.5 h-3.5" />
                  {t.dashboard.start}
                </Button>
              )}
            </div>
          </div>

          {coreStatus?.lastError && (
            <div className="text-xs text-rose-600 dark:text-rose-400 bg-rose-500/10 border border-rose-500/20 rounded-xl px-3.5 py-2.5 font-mono">
              {coreStatus.lastError}
            </div>
          )}

          <div className="flex flex-wrap items-center justify-between gap-4 pt-3 border-t border-[var(--border-subtle)]">
            <div className="space-y-1">
              <div className="text-xs font-medium text-[var(--text-muted)]">{t.dashboard.modeTitle}</div>
              <SegmentedControl
                value={currentMode}
                disabled={!coreStatus?.running || busy !== null}
                onChange={handleModeChange}
                options={[
                  { value: 'rule', label: t.dashboard.modeRule },
                  { value: 'global', label: t.dashboard.modeGlobal },
                  { value: 'direct', label: t.dashboard.modeDirect },
                ]}
              />
            </div>

            <div className="flex items-center gap-6">
              <div>
                <div className="text-xs text-[var(--text-muted)]">{t.dashboard.totalTraffic}</div>
                <div className="text-sm font-mono tabular-nums font-semibold mt-0.5 flex items-center gap-3">
                  <span className="text-emerald-600 dark:text-emerald-400">
                    ↑ {formatBytes(uploadTotal)}
                  </span>
                  <span className="text-[var(--accent-text)]">↓ {formatBytes(downloadTotal)}</span>
                </div>
              </div>
            </div>
          </div>
        </Card>

        {/* Memory & Uptime Stacked Card */}
        <div className="grid grid-cols-2 xl:grid-cols-1 gap-4">
          <Card className="flex items-center justify-between gap-4">
            <div className="space-y-1">
              <div className="text-xs font-medium text-[var(--text-muted)]">{t.dashboard.memory}</div>
              <div className="text-2xl font-bold font-mono tabular-nums tracking-tight">
                {formatBytes(memoryBytes)}
              </div>
            </div>
            <div className="w-11 h-11 rounded-2xl bg-[var(--accent-soft)] text-[var(--accent-text)] flex items-center justify-center shrink-0">
              <Cpu className="w-5 h-5" />
            </div>
          </Card>

          <Card className="flex items-center justify-between gap-4">
            <div className="space-y-1">
              <div className="text-xs font-medium text-[var(--text-muted)]">{t.dashboard.uptime}</div>
              <div className="text-2xl font-bold font-mono tabular-nums tracking-tight">
                {formatUptime(coreStatus?.uptimeSeconds ?? 0)}
              </div>
            </div>
            <div className="w-11 h-11 rounded-2xl bg-emerald-500/12 text-emerald-600 dark:text-emerald-400 flex items-center justify-center shrink-0">
              <Clock className="w-5 h-5" />
            </div>
          </Card>
        </div>
      </div>

      {/* Row 2: Live Traffic Chart + 4 Quick Stat Cards */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-5">
        <Card className="xl:col-span-2 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h3 className="text-base font-semibold">{t.dashboard.trafficTitle}</h3>
            <div className="flex items-center gap-4 text-sm font-mono tabular-nums">
              <span className="inline-flex items-center gap-1.5 text-emerald-600 dark:text-emerald-400 font-semibold">
                <ArrowUp className="w-4 h-4" />
                {t.dashboard.upload} {formatSpeed(currentUp)}
              </span>
              <span className="inline-flex items-center gap-1.5 text-[var(--accent-text)] font-semibold">
                <ArrowDown className="w-4 h-4" />
                {t.dashboard.download} {formatSpeed(currentDown)}
              </span>
            </div>
          </div>
          <TrafficChart data={traffic} />
        </Card>

        <div className="grid grid-cols-2 gap-4">
          <button
            type="button"
            onClick={() => onNavigate('connections')}
            className="fl-card p-4 text-left hover:border-[var(--accent)] transition-colors flex flex-col justify-between gap-3"
          >
            <div className="w-9 h-9 rounded-xl bg-sky-500/12 text-sky-600 dark:text-sky-400 flex items-center justify-center">
              <Activity className="w-4 h-4" />
            </div>
            <div>
              <div className="text-2xl font-bold font-mono tabular-nums">{connectionCount}</div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5">{t.dashboard.connections}</div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => onNavigate('rules')}
            className="fl-card p-4 text-left hover:border-[var(--accent)] transition-colors flex flex-col justify-between gap-3"
          >
            <div className="w-9 h-9 rounded-xl bg-violet-500/12 text-violet-600 dark:text-violet-400 flex items-center justify-center">
              <ListFilter className="w-4 h-4" />
            </div>
            <div>
              <div className="text-2xl font-bold font-mono tabular-nums">{rulesCount}</div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5">{t.dashboard.rulesCount}</div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => onNavigate('profiles')}
            className="fl-card p-4 text-left hover:border-[var(--accent)] transition-colors flex flex-col justify-between gap-3"
          >
            <div className="w-9 h-9 rounded-xl bg-[var(--accent-soft)] text-[var(--accent-text)] flex items-center justify-center">
              <FileCode2 className="w-4 h-4" />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-bold truncate">
                {coreStatus?.activeProfileName || t.dashboard.builtinProfile}
              </div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5">{t.dashboard.activeProfile}</div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => setCheckOpen(true)}
            className="fl-card p-4 text-left hover:border-[var(--accent)] transition-colors flex flex-col justify-between gap-3"
          >
            <div
              className={`w-9 h-9 rounded-xl flex items-center justify-center ${
                warningCount > 0
                  ? 'bg-amber-500/15 text-amber-600 dark:text-amber-400'
                  : 'bg-emerald-500/12 text-emerald-600 dark:text-emerald-400'
              }`}
            >
              <AlertTriangle className="w-4 h-4" />
            </div>
            <div>
              <div className="text-2xl font-bold font-mono tabular-nums">{warningCount}</div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5">{t.dashboard.warnings}</div>
            </div>
          </button>
        </div>
      </div>

      {/* Row 3: Quick Network Scenarios */}
      <Card className="space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-base font-semibold">{t.dashboard.scenariosTitle}</h3>
            <p className="text-xs text-[var(--text-muted)] mt-0.5">{t.dashboard.scenariosDesc}</p>
          </div>
          <Button variant="ghost" size="sm" onClick={() => onNavigate('overrides')}>
            {t.dashboard.configure}
          </Button>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div className="fl-tonal p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div className="flex items-start gap-3">
              <div className="w-10 h-10 rounded-2xl bg-[var(--bg-surface)] text-[var(--accent-text)] flex items-center justify-center shrink-0 shadow-xs">
                <Network className="w-5 h-5" />
              </div>
              <div>
                <div className="font-semibold text-sm">{t.dashboard.lanProxyTitle}</div>
                <p className="text-xs text-[var(--text-secondary)] mt-0.5 leading-relaxed">
                  {t.dashboard.lanProxyDesc}
                </p>
              </div>
            </div>
            <Button
              variant="secondary"
              size="sm"
              className="shrink-0"
              disabled={busy !== null}
              onClick={() => handleApplyPreset('lan-proxy')}
            >
              {t.dashboard.applyNow}
            </Button>
          </div>

          <div
            className={`fl-tonal p-4 flex flex-col gap-3 ${tunUnavailable ? 'opacity-85' : ''}`}
          >
            <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
              <div className="flex items-start gap-3">
                <div className="w-10 h-10 rounded-2xl bg-[var(--bg-surface)] text-emerald-600 dark:text-emerald-400 flex items-center justify-center shrink-0 shadow-xs">
                  <Router className="w-5 h-5" />
                </div>
                <div>
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-semibold text-sm">{t.dashboard.gatewayTitle}</span>
                    {tunUnavailable && (
                      <Badge tone="warn">{t.dashboard.gatewayRequiresContainer}</Badge>
                    )}
                  </div>
                  <p className="text-xs text-[var(--text-secondary)] mt-0.5 leading-relaxed">
                    {t.dashboard.gatewayDesc}
                  </p>
                </div>
              </div>
              <Button
                variant="secondary"
                size="sm"
                className="shrink-0"
                disabled={busy !== null || tunUnavailable}
                title={tunUnavailable ? coreStatus?.tunIncapableReason || t.dashboard.gatewayUnavailableHint : undefined}
                onClick={() => handleApplyPreset('gateway')}
              >
                {t.dashboard.applyNow}
              </Button>
            </div>
            {tunUnavailable && (
              <div className="text-xs text-amber-700 dark:text-amber-300 bg-amber-500/10 border border-amber-500/20 rounded-xl px-3 py-2 flex items-start gap-2 leading-relaxed">
                <AlertTriangle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>
                  {t.dashboard.gatewayUnavailableHint}
                  {coreStatus?.tunIncapableReason ? ` (${coreStatus.tunIncapableReason})` : ''}
                </span>
              </div>
            )}
          </div>
        </div>
      </Card>

      <CheckReportModal
        open={checkOpen}
        onClose={() => setCheckOpen(false)}
        result={coreStatus?.lastCheck ?? null}
      />
    </div>
  );
}
