import React, { useRef, useState } from 'react';
import { Download, KeyRound, Languages, Palette, Server, Upload } from 'lucide-react';
import { api } from '../lib/api';
import { useI18n } from '../context/I18nContext';
import { useTheme, type ThemeMode } from '../context/ThemeContext';
import { useLive } from '../context/LiveContext';
import { useToast } from '../context/ToastContext';
import { Button, Card, Input, SegmentedControl } from '../components/ui';

export function SettingsPage({
  authEnabled,
  fromEnv,
}: {
  authEnabled: boolean;
  fromEnv: boolean;
}) {
  const { t, lang, setLang } = useI18n();
  const { mode, setMode } = useTheme();
  const { coreStatus, refreshCore } = useLive();
  const toast = useToast();

  const [currentSecret, setCurrentSecret] = useState('');
  const [newSecret, setNewSecret] = useState('');
  const [updatingSecret, setUpdatingSecret] = useState(false);

  const importRef = useRef<HTMLInputElement | null>(null);

  const handleChangeSecret = async (e: React.FormEvent) => {
    e.preventDefault();
    setUpdatingSecret(true);
    try {
      await api.changeSecret(currentSecret, newSecret);
      setCurrentSecret('');
      setNewSecret('');
      toast.success(t.settings.updateSecret);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Update failed');
    } finally {
      setUpdatingSecret(false);
    }
  };

  const handleImport = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const parsed = JSON.parse(await file.text());
      const res = await api.importBackup(parsed);
      await refreshCore();
      if (res.reloadError) {
        toast.error(res.reloadError);
      } else {
        toast.success(t.settings.importBackup);
      }
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Import failed');
    } finally {
      e.target.value = '';
    }
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
      {/* Appearance & Language */}
      <Card className="space-y-5">
        <div className="flex items-center gap-2.5">
          <div className="w-9 h-9 rounded-xl bg-[var(--accent-soft)] text-[var(--accent-text)] flex items-center justify-center">
            <Palette className="w-4 h-4" />
          </div>
          <h2 className="text-base font-bold">{t.settings.appearance}</h2>
        </div>

        <div className="space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <span className="text-sm font-medium">{t.settings.theme}</span>
            <SegmentedControl<ThemeMode>
              value={mode}
              onChange={setMode}
              options={[
                { value: 'light', label: t.app.themeLight },
                { value: 'dark', label: t.app.themeDark },
                { value: 'system', label: t.app.themeSystem },
              ]}
            />
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-[var(--border-subtle)]">
            <span className="text-sm font-medium inline-flex items-center gap-2">
              <Languages className="w-4 h-4 text-[var(--text-muted)]" />
              {t.settings.language}
            </span>
            <SegmentedControl<'zh' | 'en'>
              value={lang}
              onChange={setLang}
              options={[
                { value: 'zh', label: '简体中文' },
                { value: 'en', label: 'English' },
              ]}
            />
          </div>
        </div>
      </Card>

      {/* About & Versions */}
      <Card className="space-y-5">
        <div className="flex items-center gap-2.5">
          <div className="w-9 h-9 rounded-xl bg-emerald-500/12 text-emerald-600 dark:text-emerald-400 flex items-center justify-center">
            <Server className="w-4 h-4" />
          </div>
          <h2 className="text-base font-bold">{t.settings.about}</h2>
        </div>

        <dl className="grid grid-cols-2 gap-3 text-sm">
          <div className="fl-tonal p-3">
            <dt className="text-xs text-[var(--text-muted)]">{t.settings.concordCore}</dt>
            <dd className="font-mono font-semibold mt-1">{coreStatus?.concordVersion || '—'}</dd>
          </div>
          <div className="fl-tonal p-3">
            <dt className="text-xs text-[var(--text-muted)]">{t.settings.controlPlane}</dt>
            <dd className="font-mono font-semibold mt-1">{coreStatus?.controlVersion || '—'}</dd>
          </div>
          <div className="fl-tonal p-3">
            <dt className="text-xs text-[var(--text-muted)]">{t.settings.platform}</dt>
            <dd className="font-mono font-semibold mt-1">{coreStatus?.platform || '—'}</dd>
          </div>
          <div className="fl-tonal p-3">
            <dt className="text-xs text-[var(--text-muted)]">{t.settings.coreAddr}</dt>
            <dd className="font-mono font-semibold mt-1">{coreStatus?.coreAddr || '—'}</dd>
          </div>
        </dl>
      </Card>

      {/* Security / Secret */}
      {authEnabled && (
        <Card className="space-y-4">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-xl bg-amber-500/15 text-amber-600 dark:text-amber-400 flex items-center justify-center">
              <KeyRound className="w-4 h-4" />
            </div>
            <h2 className="text-base font-bold">{t.settings.security}</h2>
          </div>

          {fromEnv && (
            <div className="text-xs text-amber-700 dark:text-amber-300 bg-amber-500/10 border border-amber-500/20 rounded-xl p-3 leading-relaxed">
              {t.settings.envSecretNotice}
            </div>
          )}

          <form onSubmit={handleChangeSecret} className="space-y-3">
            <div className="space-y-1">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.settings.currentSecret}
              </label>
              <Input
                type="password"
                required
                value={currentSecret}
                onChange={(e) => setCurrentSecret(e.target.value)}
              />
            </div>
            <div className="space-y-1">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.settings.newSecret}
              </label>
              <Input
                type="password"
                required
                minLength={6}
                value={newSecret}
                onChange={(e) => setNewSecret(e.target.value)}
              />
            </div>
            <Button type="submit" variant="primary" disabled={updatingSecret}>
              {t.settings.updateSecret}
            </Button>
          </form>
        </Card>
      )}

      {/* Backup & Restore */}
      <Card className="space-y-4 flex flex-col justify-between">
        <div className="space-y-3">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-xl bg-sky-500/12 text-sky-600 dark:text-sky-400 flex items-center justify-center">
              <Download className="w-4 h-4" />
            </div>
            <h2 className="text-base font-bold">{t.settings.backup}</h2>
          </div>
          <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
            {t.settings.backupDesc}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-3 pt-2">
          <a
            href="/api/v1/backup/export"
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-sm font-medium transition-colors"
          >
            <Download className="w-4 h-4" />
            {t.settings.exportBackup}
          </a>
          <Button variant="secondary" onClick={() => importRef.current?.click()}>
            <Upload className="w-4 h-4" />
            {t.settings.importBackup}
          </Button>
          <input
            ref={importRef}
            type="file"
            accept=".json"
            className="hidden"
            onChange={handleImport}
          />
        </div>
      </Card>
    </div>
  );
}
