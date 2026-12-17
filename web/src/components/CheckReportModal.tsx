import { AlertTriangle, CheckCircle2, Info, XCircle } from 'lucide-react';
import type { CheckResult } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { Badge, Button, Modal } from './ui';

export function CheckReportModal({
  open,
  onClose,
  result,
}: {
  open: boolean;
  onClose: () => void;
  result: CheckResult | null;
}) {
  const { t } = useI18n();

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={t.profiles.checkTitle}
      width="max-w-2xl"
      footer={<Button onClick={onClose}>{t.profiles.cancel}</Button>}
    >
      {!result ? null : (
        <div className="space-y-4">
          <div
            className={`p-4 rounded-2xl flex items-start gap-3 border ${
              result.valid
                ? 'bg-emerald-500/10 border-emerald-500/20 text-emerald-700 dark:text-emerald-300'
                : 'bg-rose-500/10 border-rose-500/20 text-rose-700 dark:text-rose-300'
            }`}
          >
            {result.valid ? (
              <CheckCircle2 className="w-5 h-5 shrink-0 mt-0.5" />
            ) : (
              <XCircle className="w-5 h-5 shrink-0 mt-0.5" />
            )}
            <div className="min-w-0 flex-1">
              <div className="font-semibold text-sm">
                {result.valid ? t.profiles.checkPassed : t.profiles.checkFailed}
              </div>
              {result.error && (
                <pre className="mt-1.5 text-xs font-mono whitespace-pre-wrap break-all opacity-90">
                  {result.error}
                </pre>
              )}
            </div>
          </div>

          {result.warnings && result.warnings.length > 0 ? (
            <div className="space-y-2.5">
              {result.warnings.map((w, idx) => {
                const isWarn = w.level === 'warning';
                return (
                  <div
                    key={`${w.code}-${idx}`}
                    className="fl-tonal p-3.5 flex items-start gap-3 text-sm"
                  >
                    {isWarn ? (
                      <AlertTriangle className="w-4 h-4 text-amber-500 shrink-0 mt-0.5" />
                    ) : (
                      <Info className="w-4 h-4 text-sky-500 shrink-0 mt-0.5" />
                    )}
                    <div className="min-w-0 flex-1 space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <Badge tone={isWarn ? 'warn' : 'accent'}>{w.level}</Badge>
                        <code className="text-xs text-[var(--text-muted)]">{w.code}</code>
                        {(w.path || w.key) && (
                          <code className="text-xs px-1.5 py-0.5 rounded bg-[var(--bg-surface)] text-[var(--text-secondary)]">
                            {w.path || w.key}
                          </code>
                        )}
                      </div>
                      <p className="text-xs text-[var(--text-primary)] leading-relaxed break-words">
                        {w.message}
                      </p>
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            result.valid && (
              <p className="text-sm text-[var(--text-secondary)] text-center py-4">
                {t.profiles.noWarnings}
              </p>
            )
          )}
        </div>
      )}
    </Modal>
  );
}
