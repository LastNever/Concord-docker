import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  Edit3,
  FileCode2,
  Link2,
  Plus,
  RefreshCw,
  ShieldAlert,
  Trash2,
  Upload,
} from 'lucide-react';
import { api, ApiError } from '../lib/api';
import type { CheckResult, ProfileMeta, ProfilesState } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { useLive } from '../context/LiveContext';
import { formatBytes, formatDate } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, Modal, Switch, Textarea } from '../components/ui';
import { CheckReportModal } from '../components/CheckReportModal';

export function ProfilesPage() {
  const { t } = useI18n();
  const toast = useToast();
  const { refreshCore } = useLive();

  const [state, setState] = useState<ProfilesState>({ activeId: '', items: [] });
  const [busyId, setBusyId] = useState<string | null>(null);

  // Create modal
  const [createMode, setCreateMode] = useState<'url' | 'inline' | null>(null);
  const [formName, setFormName] = useState('');
  const [formUrl, setFormUrl] = useState('');
  const [formContent, setFormContent] = useState('');
  const [formAutoUpdate, setFormAutoUpdate] = useState(true);
  const [formInterval, setFormInterval] = useState(24);
  const [formActivate, setFormActivate] = useState(true);
  const [submitting, setSubmitting] = useState(false);

  // Editor modal
  const [editing, setEditing] = useState<{ meta: ProfileMeta; content: string } | null>(null);
  const [savingEdit, setSavingEdit] = useState(false);

  // Check report modal
  const [checkResult, setCheckResult] = useState<CheckResult | null>(null);
  const [checkOpen, setCheckOpen] = useState(false);

  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const load = useCallback(async () => {
    try {
      const res = await api.listProfiles();
      setState(res);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Failed to load profiles');
    }
  }, [toast]);

  useEffect(() => {
    load();
  }, [load]);

  const openCreate = (mode: 'url' | 'inline') => {
    setCreateMode(mode);
    setFormName('');
    setFormUrl('');
    setFormContent('');
    setFormAutoUpdate(mode === 'url');
    setFormInterval(24);
    setFormActivate(true);
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!createMode) return;
    setSubmitting(true);
    try {
      const res = await api.createProfile({
        name: formName,
        type: createMode,
        url: createMode === 'url' ? formUrl : undefined,
        content: createMode === 'inline' ? formContent : undefined,
        autoUpdate: createMode === 'url' ? formAutoUpdate : false,
        updateIntervalHours: formInterval,
        activate: formActivate,
      });
      setCreateMode(null);
      await load();
      await refreshCore();
      if (res.reloadError) {
        toast.error(res.reloadError);
        if (res.check) {
          setCheckResult(res.check);
          setCheckOpen(true);
        }
      } else {
        toast.success(t.profiles.save);
      }
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Create failed');
    } finally {
      setSubmitting(false);
    }
  };

  const handleUploadFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    const baseName = file.name.replace(/\.(ya?ml)$/i, '');
    setSubmitting(true);
    try {
      const res = await api.createProfile({
        name: baseName,
        type: 'file',
        content: text,
        activate: true,
      });
      await load();
      await refreshCore();
      if (res.reloadError) {
        toast.error(res.reloadError);
        if (res.check) {
          setCheckResult(res.check);
          setCheckOpen(true);
        }
      } else {
        toast.success(`${baseName} imported`);
      }
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Upload failed');
    } finally {
      setSubmitting(false);
      e.target.value = '';
    }
  };

  const handleActivate = async (id: string) => {
    setBusyId(id);
    try {
      await api.activateProfile(id);
      await load();
      await refreshCore();
      toast.success(t.profiles.active);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Activation failed');
    } finally {
      setBusyId(null);
    }
  };

  const handleRefresh = async (id: string) => {
    setBusyId(id);
    try {
      const res = await api.refreshProfile(id);
      await load();
      await refreshCore();
      if (res.reloadError) {
        toast.error(res.reloadError);
      } else {
        toast.success(t.profiles.refresh);
      }
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Refresh failed');
    } finally {
      setBusyId(null);
    }
  };

  const handleOpenEdit = async (id: string) => {
    setBusyId(id);
    try {
      const res = await api.getProfile(id);
      setEditing(res);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Failed to open profile');
    } finally {
      setBusyId(null);
    }
  };

  const handleSaveEdit = async () => {
    if (!editing) return;
    setSavingEdit(true);
    try {
      await api.updateProfile(editing.meta.id, {
        name: editing.meta.name,
        content: editing.content,
        autoUpdate: editing.meta.autoUpdate,
        updateIntervalHours: editing.meta.updateIntervalHours,
        apply: true,
      });
      setEditing(null);
      await load();
      await refreshCore();
      toast.success(t.profiles.save);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Save failed');
    } finally {
      setSavingEdit(false);
    }
  };

  const handleCheckProfile = async (id: string) => {
    setBusyId(id);
    try {
      const res = await api.checkProfile(id);
      setCheckResult(res);
      setCheckOpen(true);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Check failed');
    } finally {
      setBusyId(null);
    }
  };

  const handleCheckEditing = async () => {
    if (!editing) return;
    try {
      const res = await api.checkYaml(editing.content, true);
      setCheckResult(res);
      setCheckOpen(true);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Check failed');
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm(t.profiles.confirmDelete)) return;
    setBusyId(id);
    try {
      await api.deleteProfile(id);
      await load();
      await refreshCore();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Delete failed');
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="space-y-5">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <Button variant="primary" onClick={() => openCreate('url')}>
            <Link2 className="w-4 h-4" />
            {t.profiles.addUrl}
          </Button>
          <Button variant="secondary" onClick={() => openCreate('inline')}>
            <Plus className="w-4 h-4" />
            {t.profiles.newYaml}
          </Button>
          <Button variant="secondary" onClick={() => fileInputRef.current?.click()}>
            <Upload className="w-4 h-4" />
            {t.profiles.upload}
          </Button>
          <input
            ref={fileInputRef}
            type="file"
            accept=".yaml,.yml,.txt"
            className="hidden"
            onChange={handleUploadFile}
          />
        </div>
      </div>

      {/* Profiles Grid */}
      {state.items.length === 0 ? (
        <EmptyState
          icon={<FileCode2 className="w-6 h-6" />}
          message={t.profiles.empty}
          action={
            <Button variant="primary" onClick={() => openCreate('url')}>
              <Link2 className="w-4 h-4" />
              {t.profiles.addUrl}
            </Button>
          }
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {state.items.map((p) => {
            const isActive = p.id === state.activeId;
            const sub = p.subscription;
            const used = sub ? sub.upload + sub.download : 0;
            const pct = sub && sub.total > 0 ? Math.min(100, (used / sub.total) * 100) : 0;

            return (
              <Card
                key={p.id}
                className={`flex flex-col justify-between gap-4 transition-all ${
                  isActive ? 'ring-2 ring-[var(--accent)]' : ''
                }`}
              >
                <div className="space-y-3">
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <h3 className="font-bold text-base truncate">{p.name}</h3>
                        {isActive && (
                          <Badge tone="accent">
                            <CheckCircle2 className="w-3 h-3" />
                            {t.profiles.active}
                          </Badge>
                        )}
                      </div>
                      <div className="flex items-center gap-2 mt-1 text-xs text-[var(--text-muted)]">
                        <Badge tone="neutral">{p.type.toUpperCase()}</Badge>
                        <span>{formatBytes(p.size)}</span>
                        <span>· {formatDate(p.updatedAt)}</span>
                      </div>
                    </div>
                  </div>

                  {p.url && (
                    <div className="text-xs font-mono text-[var(--text-muted)] truncate bg-[var(--bg-tonal)] rounded-xl px-3 py-1.5">
                      {p.url}
                    </div>
                  )}

                  {sub && sub.total > 0 && (
                    <div className="space-y-1.5">
                      <div className="flex items-center justify-between text-xs font-mono tabular-nums">
                        <span className="text-[var(--text-secondary)]">
                          {t.profiles.used} {formatBytes(used)} / {formatBytes(sub.total)}
                        </span>
                        <span className="text-[var(--text-muted)]">
                          {sub.expire > 0 ? `${t.profiles.expire} ${formatDate(sub.expire)}` : t.profiles.never}
                        </span>
                      </div>
                      <div className="h-2 rounded-full bg-[var(--bg-tonal)] overflow-hidden">
                        <div
                          className={`h-full rounded-full transition-all ${
                            pct > 90 ? 'bg-rose-500' : pct > 75 ? 'bg-amber-500' : 'bg-[var(--accent)]'
                          }`}
                          style={{ width: `${pct}%` }}
                        />
                      </div>
                    </div>
                  )}

                  {p.lastError && (
                    <div className="text-xs text-rose-600 dark:text-rose-400 bg-rose-500/10 rounded-xl px-3 py-2">
                      {p.lastError}
                    </div>
                  )}
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-[var(--border-subtle)]">
                  <div className="flex items-center gap-1.5">
                    {!isActive && (
                      <Button
                        variant="primary"
                        size="sm"
                        disabled={busyId === p.id}
                        onClick={() => handleActivate(p.id)}
                      >
                        {t.profiles.activate}
                      </Button>
                    )}
                    {p.type === 'url' && (
                      <Button
                        variant="secondary"
                        size="sm"
                        disabled={busyId === p.id}
                        onClick={() => handleRefresh(p.id)}
                      >
                        <RefreshCw className={`w-3.5 h-3.5 ${busyId === p.id ? 'animate-spin' : ''}`} />
                        {t.profiles.refresh}
                      </Button>
                    )}
                    <Button variant="secondary" size="sm" onClick={() => handleOpenEdit(p.id)}>
                      <Edit3 className="w-3.5 h-3.5" />
                      {t.profiles.edit}
                    </Button>
                  </div>

                  <div className="flex items-center gap-1">
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => handleCheckProfile(p.id)}
                      title={t.profiles.runCheck}
                    >
                      <ShieldAlert className="w-3.5 h-3.5" />
                      {t.profiles.check}
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => handleDelete(p.id)}
                      className="text-rose-500 hover:bg-rose-500/10"
                      aria-label={t.profiles.delete}
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </Button>
                  </div>
                </div>
              </Card>
            );
          })}
        </div>
      )}

      {/* Create Profile Modal */}
      <Modal
        open={createMode !== null}
        onClose={() => setCreateMode(null)}
        title={createMode === 'url' ? t.profiles.addUrl : t.profiles.newYaml}
        footer={
          <>
            <Button variant="ghost" onClick={() => setCreateMode(null)}>
              {t.profiles.cancel}
            </Button>
            <Button variant="primary" disabled={submitting} onClick={handleCreate}>
              {t.profiles.save}
            </Button>
          </>
        }
      >
        <form onSubmit={handleCreate} className="space-y-4">
          <div className="space-y-1.5">
            <label className="text-xs font-medium text-[var(--text-secondary)]">{t.profiles.name}</label>
            <Input
              value={formName}
              onChange={(e) => setFormName(e.target.value)}
              placeholder="e.g. Home Subscription"
            />
          </div>

          {createMode === 'url' ? (
            <>
              <div className="space-y-1.5">
                <label className="text-xs font-medium text-[var(--text-secondary)]">{t.profiles.url}</label>
                <Input
                  required
                  type="url"
                  value={formUrl}
                  onChange={(e) => setFormUrl(e.target.value)}
                  placeholder="https://example.com/subscription.yaml"
                />
              </div>
              <div className="flex items-center justify-between fl-tonal p-3.5">
                <span className="text-sm font-medium">{t.profiles.autoUpdate}</span>
                <Switch checked={formAutoUpdate} onChange={setFormAutoUpdate} />
              </div>
              {formAutoUpdate && (
                <div className="space-y-1.5">
                  <label className="text-xs font-medium text-[var(--text-secondary)]">
                    {t.profiles.intervalHours}
                  </label>
                  <Input
                    type="number"
                    min={1}
                    max={720}
                    value={formInterval}
                    onChange={(e) => setFormInterval(Number(e.target.value) || 24)}
                  />
                </div>
              )}
            </>
          ) : (
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">YAML</label>
              <Textarea
                rows={12}
                className="font-mono text-xs"
                value={formContent}
                onChange={(e) => setFormContent(e.target.value)}
                placeholder="mixed-port: 7890&#10;mode: rule&#10;rules:&#10;  - MATCH,DIRECT"
              />
            </div>
          )}

          <div className="flex items-center justify-between fl-tonal p-3.5">
            <span className="text-sm font-medium">{t.profiles.activateNow}</span>
            <Switch checked={formActivate} onChange={setFormActivate} />
          </div>
        </form>
      </Modal>

      {/* Edit Profile Modal */}
      <Modal
        open={editing !== null}
        onClose={() => setEditing(null)}
        title={editing ? `${t.profiles.edit} — ${editing.meta.name}` : ''}
        width="max-w-4xl"
        footer={
          <>
            <Button variant="secondary" onClick={handleCheckEditing}>
              <ShieldAlert className="w-4 h-4" />
              {t.profiles.runCheck}
            </Button>
            <div className="flex-1" />
            <Button variant="ghost" onClick={() => setEditing(null)}>
              {t.profiles.cancel}
            </Button>
            <Button variant="primary" disabled={savingEdit} onClick={handleSaveEdit}>
              {t.profiles.save}
            </Button>
          </>
        }
      >
        {editing && (
          <div className="space-y-3">
            <Input
              value={editing.meta.name}
              onChange={(e) =>
                setEditing({ ...editing, meta: { ...editing.meta, name: e.target.value } })
              }
            />
            <Textarea
              rows={20}
              className="font-mono text-xs leading-relaxed"
              spellCheck={false}
              value={editing.content}
              onChange={(e) => setEditing({ ...editing, content: e.target.value })}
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
