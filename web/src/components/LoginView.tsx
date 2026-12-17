import React, { useState } from 'react';
import { Lock, Sun, Moon, Monitor, Languages, ArrowRight } from 'lucide-react';
import { api } from '../lib/api';
import { useI18n } from '../context/I18nContext';
import { useTheme } from '../context/ThemeContext';
import { BrandLogo } from './BrandLogo';
import { Button, Input } from './ui';

export function LoginView({ onSuccess }: { onSuccess: () => void }) {
  const { t, lang, toggle } = useI18n();
  const { mode, cycle } = useTheme();
  const [secret, setSecret] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!secret.trim()) return;
    setLoading(true);
    setError('');
    try {
      await api.login(secret.trim());
      onSuccess();
    } catch {
      setError(t.login.failed);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex flex-col items-center justify-center p-4 relative overflow-hidden">
      <div className="pointer-events-none absolute -top-40 -left-32 w-96 h-96 rounded-full bg-indigo-500/15 blur-3xl" />
      <div className="pointer-events-none absolute -bottom-40 -right-32 w-96 h-96 rounded-full bg-sky-500/15 blur-3xl" />

      <div className="fixed top-4 right-4 flex items-center gap-2">
        <Button variant="secondary" size="sm" onClick={toggle}>
          <Languages className="w-3.5 h-3.5" />
          {lang === 'zh' ? 'EN' : '中文'}
        </Button>
        <Button variant="secondary" size="sm" onClick={cycle} aria-label="Toggle theme">
          {mode === 'light' ? (
            <Sun className="w-3.5 h-3.5" />
          ) : mode === 'dark' ? (
            <Moon className="w-3.5 h-3.5" />
          ) : (
            <Monitor className="w-3.5 h-3.5" />
          )}
        </Button>
      </div>

      <div className="fl-card w-full max-w-md p-7 sm:p-8 relative z-10">
        <div className="flex flex-col items-center text-center mb-6">
          <BrandLogo className="w-14 h-14 mb-4 shadow-lg shadow-indigo-500/20 rounded-2xl" />
          <h1 className="text-2xl font-bold tracking-tight text-[var(--text-primary)]">
            {t.login.title}
          </h1>
          <p className="text-sm text-[var(--text-secondary)] mt-1.5 leading-relaxed">
            {t.login.subtitle}
          </p>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div className="space-y-1.5">
            <label
              htmlFor="concord-secret"
              className="text-xs font-medium text-[var(--text-secondary)] flex items-center gap-1.5"
            >
              <Lock className="w-3.5 h-3.5" />
              {t.login.label}
            </label>
            <Input
              id="concord-secret"
              type="password"
              autoFocus
              value={secret}
              onChange={(e) => setSecret(e.target.value)}
              placeholder={t.login.placeholder}
            />
          </div>

          {error && (
            <div className="text-xs text-rose-600 dark:text-rose-400 bg-rose-500/10 border border-rose-500/20 rounded-xl px-3.5 py-2.5">
              {error}
            </div>
          )}

          <Button type="submit" variant="primary" disabled={loading || !secret.trim()} className="w-full py-2.5">
            <span>{t.login.submit}</span>
            <ArrowRight className="w-4 h-4" />
          </Button>
        </form>

        <p className="mt-5 text-xs text-[var(--text-muted)] leading-relaxed bg-[var(--bg-tonal)] rounded-xl p-3">
          {t.login.hint}
        </p>
      </div>
    </div>
  );
}
