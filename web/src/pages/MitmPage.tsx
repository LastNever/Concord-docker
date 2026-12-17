import React, { useCallback, useEffect, useState } from 'react';
import {
  Download,
  Edit3,
  Plus,
  RefreshCw,
  Save,
  ShieldCheck,
  Trash2,
} from 'lucide-react';
import { api, ApiError } from '../lib/api';
import type { CheckResult, MitmConfig, MitmModule, MitmResponse } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { useLive } from '../context/LiveContext';
import { formatDate } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, Modal, Switch, Textarea } from '../components/ui';
import { CheckReportModal } from '../components/CheckReportModal';

const linesToArr = (v: string) =>
  v
    .split('\n')
    .map((s) => s.trim())
    .filter(Boolean);

export function MitmPage() {
  const { t } = useI18n();
  const toast = useToast();
  const { refreshCore } = useLive();

  const [data, setData] = useState<MitmResponse | null>(null);
  const [cfg, setCfg] = useState<MitmConfig | null>(null);
  const [saving, setSaving] = useState(false);

  const [addOpen, setAddOpen] = useState(false);
  const [modName, setModName] = useState('');
  const [modFormat, setModFormat] = useState('auto');
  const [modUrl, setModUrl] = useState('');
  const [modContent, setModContent] = useState('');
  const [modEnabled, setModEnabled] = useState(true);

  const [editMod, setEditMod] = useState<MitmModule | null>(null);
  const [checkResult, setCheckResult] = useState<CheckResult | null>(null);
  const [checkOpen, setCheckOpen] = useState(false);

  const load = useCallback(async () => {
    try {
      const res = await api.getMitm();
      setData(res);
      setCfg(res.config);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Failed to load MITM config');
    }
  }, [toast]);

  useEffect(() => {
    load();
  }, [load]);

  const handleSave = async () => {
    if (!cfg) return;
    setSaving(true);
    try {
      await api.saveMitm(cfg);
      await load();
      await refreshCore();
      toast.success(t.mitm.saveMitm);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Save MITM failed');
    } finally {
      setSaving(false);
    }
  };

  const handleAddModule = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    try {
      const res = await api.addMitmModule({
        name: modName,
        format: modFormat,
        url: modUrl,
        content: modContent,
        enabled: modEnabled,
      });
      setCfg(res.config);
      setAddOpen(false);
      setModName('');
      setModUrl('');
      setModContent('');
      await refreshCore();
      toast.success(t.mitm.addModule);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Add module failed');
    } finally {
      setSaving(false);
    }
  };

  const handleToggleModule = async (mod: MitmModule) => {
    try {
      const res = await api.updateMitmModule(mod.id, { enabled: !mod.enabled });
      setCfg(res.config);
      await refreshCore();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Toggle failed');
    }
  };

  const handleSaveEditModule = async () => {
    if (!editMod) return;
    setSaving(true);
    try {
      const res = await api.updateMitmModule(editMod.id, {
        name: editMod.name,
        format: editMod.format,
        content: editMod.content,
        enabled: editMod.enabled,
      });
      setCfg(res.config);
      setEditMod(null);
      await refreshCore();
      toast.success(t.profiles.save);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Update module failed');
    } finally {
      setSaving(false);
    }
  };

  const handleDeleteModule = async (id: string) => {
    try {
      const res = await api.deleteMitmModule(id);
      setCfg(res.config);
      await refreshCore();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Delete failed');
    }
  };

  const handleRefreshModule = async (id: string) => {
    try {
      const res = await api.refreshMitmModule(id);
      setCfg(res.config);
      await refreshCore();
      toast.success(t.profiles.refresh);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Refresh failed');
    }
  };

  if (!cfg || !data) return null;

  return (
    <div className="space-y-5">
      {/* Master Header */}
      <Card className="space-y-4">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="max-w-2xl">
            <div className="flex items-center gap-2.5">
              <h2 className="text-base font-bold">{t.mitm.title}</h2>
              <Badge tone={cfg.enable ? 'success' : 'neutral'}>
                {cfg.enable ? 'ON' : 'OFF'}
              </Badge>
            </div>
            <p className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed">{t.mitm.subtitle}</p>
          </div>
          <Button variant="primary" size="sm" disabled={saving} onClick={handleSave}>
            <Save className="w-4 h-4" />
            {t.mitm.saveMitm}
          </Button>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-3.5">
          <div className="fl-tonal p-4 flex items-center justify-between">
            <span className="text-sm font-medium">{t.mitm.enable}</span>
            <Switch checked={cfg.enable} onChange={(enable) => setCfg({ ...cfg, enable })} />
          </div>
          <div className="fl-tonal p-4 flex items-center justify-between">
            <span className="text-sm font-medium">{t.mitm.skipVerify}</span>
            <Switch
              checked={cfg.skipServerCertVerify}
              onChange={(skipServerCertVerify) => setCfg({ ...cfg, skipServerCertVerify })}
            />
          </div>
          <div className="fl-tonal p-4 flex items-center justify-between">
            <span className="text-sm font-medium">{t.mitm.h2}</span>
            <Switch checked={cfg.h2} onChange={(h2) => setCfg({ ...cfg, h2 })} />
          </div>
        </div>
      </Card>

      {/* Hostnames & CA Info */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-5">
        <Card className="xl:col-span-2 space-y-4">
          <div className="space-y-1.5">
            <label className="text-sm font-semibold">{t.mitm.hostnames}</label>
            <p className="text-xs text-[var(--text-muted)]">{t.mitm.hostnamesHint}</p>
            <Textarea
              rows={5}
              className="font-mono text-xs"
              placeholder="*.example.com&#10;-api.example.com"
              value={(cfg.hostname ?? []).join('\n')}
              onChange={(e) => setCfg({ ...cfg, hostname: linesToArr(e.target.value) })}
            />
          </div>

          <div className="space-y-2.5 pt-2 border-t border-[var(--border-subtle)]">
            <div className="text-sm font-semibold">{t.mitm.limitsTitle}</div>
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
              {(
                [
                  ['scriptConcurrency', 'script-concurrency'],
                  ['maxSessions', 'max-sessions'],
                  ['maxBodySize', 'max-body-size (B)'],
                  ['bodyBuffer', 'body-buffer (B)'],
                  ['scriptMemory', 'script-memory (B)'],
                  ['certificateCache', 'cert-cache'],
                  ['captureEntries', 'capture-entries'],
                  ['captureBytes', 'capture-bytes (B)'],
                ] as const
              ).map(([key, label]) => (
                <div key={key} className="space-y-1">
                  <label className="text-[11px] font-mono text-[var(--text-muted)]">{label}</label>
                  <Input
                    type="number"
                    min={0}
                    value={cfg.limits[key] ?? 0}
                    onChange={(e) =>
                      setCfg({
                        ...cfg,
                        limits: { ...cfg.limits, [key]: Math.max(0, Number(e.target.value) || 0) },
                      })
                    }
                  />
                </div>
              ))}
            </div>
          </div>
        </Card>

        <Card className="flex flex-col justify-between gap-4">
          <div className="space-y-3">
            <div className="w-11 h-11 rounded-2xl bg-[var(--accent-soft)] text-[var(--accent-text)] flex items-center justify-center">
              <ShieldCheck className="w-5 h-5" />
            </div>
            <div>
              <h3 className="text-base font-bold">{t.mitm.caTitle}</h3>
              <p className="text-xs text-[var(--text-secondary)] mt-1.5 leading-relaxed">
                {data.caAvailable ? t.mitm.caReady : t.mitm.caPending}
              </p>
            </div>
            <div className="fl-tonal p-3 text-xs font-mono text-[var(--text-muted)] break-all">
              {data.mitmDir}
            </div>
          </div>

          {data.caAvailable ? (
            <a
              href="/api/v1/mitm/ca"
              className="inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-xl bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-sm font-medium transition-colors"
            >
              <Download className="w-4 h-4" />
              {t.mitm.downloadCa}
            </a>
          ) : (
            <Button variant="secondary" disabled className="w-full">
              <Download className="w-4 h-4" />
              {t.mitm.downloadCa}
            </Button>
          )}
        </Card>
      </div>

      {/* Modules Manager */}
      <Card className="space-y-4">
        <div className="flex items-center justify-between gap-3">
          <h3 className="text-base font-bold">{t.mitm.modulesTitle}</h3>
          <Button variant="primary" size="sm" onClick={() => setAddOpen(true)}>
            <Plus className="w-4 h-4" />
            {t.mitm.addModule}
          </Button>
        </div>

        {cfg.modules.length === 0 ? (
          <EmptyState icon={<ShieldCheck className="w-6 h-6" />} message={t.mitm.emptyModules} />
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
            {cfg.modules.map((mod) => (
              <div key={mod.id} className="fl-tonal p-4 flex flex-col justify-between gap-3">
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="font-semibold text-sm truncate">{mod.name}</span>
                      <Badge tone="accent">{mod.format.toUpperCase()}</Badge>
                    </div>
                    <div className="text-[11px] text-[var(--text-muted)] mt-1">
                      {formatDate(mod.updatedAt)}
                      {mod.url ? ` · ${mod.url}` : ''}
                    </div>
                  </div>
                  <Switch checked={mod.enabled} onChange={() => handleToggleModule(mod)} />
                </div>

                <div className="flex items-center justify-end gap-1.5 pt-2 border-t border-[var(--border-subtle)]">
                  {mod.url && (
                    <Button variant="ghost" size="sm" onClick={() => handleRefreshModule(mod.id)}>
                      <RefreshCw className="w-3.5 h-3.5" />
                    </Button>
                  )}
                  <Button variant="ghost" size="sm" onClick={() => setEditMod(mod)}>
                    <Edit3 className="w-3.5 h-3.5" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => handleDeleteModule(mod.id)}
                    className="text-rose-500 hover:bg-rose-500/10"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </Button>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>

      {/* Add Module Modal */}
      <Modal
        open={addOpen}
        onClose={() => setAddOpen(false)}
        title={t.mitm.addModule}
        footer={
          <>
            <Button variant="ghost" onClick={() => setAddOpen(false)}>
              {t.profiles.cancel}
            </Button>
            <Button variant="primary" disabled={saving} onClick={handleAddModule}>
              {t.profiles.save}
            </Button>
          </>
        }
      >
        <form onSubmit={handleAddModule} className="space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.mitm.moduleName}
              </label>
              <Input value={modName} onChange={(e) => setModName(e.target.value)} placeholder="AdBlock" />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.mitm.moduleFormat}
              </label>
              <select
                value={modFormat}
                onChange={(e) => setModFormat(e.target.value)}
                className="w-full px-3.5 py-2 rounded-xl text-sm bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
              >
                <option value="auto">Auto Detect</option>
                <option value="surge">Surge (.sgmodule)</option>
                <option value="loon">Loon Plugin</option>
                <option value="qx">Quantumult X</option>
                <option value="stash">Stash (.stoverride)</option>
              </select>
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-medium text-[var(--text-secondary)]">
              {t.mitm.importUrl}
            </label>
            <Input
              type="url"
              value={modUrl}
              onChange={(e) => setModUrl(e.target.value)}
              placeholder="https://raw.githubusercontent.com/.../module.sgmodule"
            />
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-medium text-[var(--text-secondary)]">
              {t.mitm.moduleContent}
            </label>
            <Textarea
              rows={9}
              className="font-mono text-xs"
              value={modContent}
              onChange={(e) => setModContent(e.target.value)}
              placeholder="#!name=Example&#10;[MITM]&#10;hostname = %APPEND% api.example.com"
            />
          </div>

          <div className="flex items-center justify-between fl-tonal p-3.5">
            <span className="text-sm font-medium">{t.rules.enabled}</span>
            <Switch checked={modEnabled} onChange={setModEnabled} />
          </div>
        </form>
      </Modal>

      {/* Edit Module Modal */}
      <Modal
        open={editMod !== null}
        onClose={() => setEditMod(null)}
        title={editMod ? `${t.profiles.edit} — ${editMod.name}` : ''}
        width="max-w-3xl"
        footer={
          <>
            <Button variant="ghost" onClick={() => setEditMod(null)}>
              {t.profiles.cancel}
            </Button>
            <Button variant="primary" disabled={saving} onClick={handleSaveEditModule}>
              {t.profiles.save}
            </Button>
          </>
        }
      >
        {editMod && (
          <div className="space-y-3">
            <Input
              value={editMod.name}
              onChange={(e) => setEditMod({ ...editMod, name: e.target.value })}
            />
            <Textarea
              rows={16}
              className="font-mono text-xs"
              value={editMod.content}
              onChange={(e) => setEditMod({ ...editMod, content: e.target.value })}
            />
          </div>
        )}
      </Modal>

      <CheckReportModal
        open={checkOpen}
        onClose={() => setCheckOpen(false)}
        result={checkResult}
      />
    </div>
  );
}
