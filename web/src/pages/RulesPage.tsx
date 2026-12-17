import { useCallback, useEffect, useMemo, useState } from 'react';
import { ListFilter, RefreshCw, Search } from 'lucide-react';
import { api } from '../lib/api';
import type { ClashRule } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { formatDate } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, Switch } from '../components/ui';

export function RulesPage() {
  const { t } = useI18n();
  const toast = useToast();

  const [rules, setRules] = useState<ClashRule[]>([]);
  const [search, setSearch] = useState('');
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    try {
      const res = await api.clashRules();
      setRules((res.rules ?? []).map((r, i) => ({ ...r, index: r.index ?? i })));
    } catch {
      // core may be stopped
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return rules;
    return rules.filter(
      (r) =>
        r.type.toLowerCase().includes(q) ||
        r.payload.toLowerCase().includes(q) ||
        r.proxy.toLowerCase().includes(q),
    );
  }, [rules, search]);

  const handleToggle = async (rule: ClashRule) => {
    const idx = rule.index ?? 0;
    const nextDisabled = !rule.extra?.disabled;
    try {
      await api.clashDisableRules({ [String(idx)]: nextDisabled });
      setRules((prev) =>
        prev.map((r) =>
          (r.index ?? 0) === idx ? { ...r, extra: { ...r.extra, disabled: nextDisabled } } : r,
        ),
      );
      toast.success(t.rules.toggled);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Rule toggle failed');
    }
  };

  return (
    <div className="space-y-5">
      <Card padding="p-4" className="flex flex-wrap items-center justify-between gap-3">
        <div className="relative flex-1 min-w-[220px] max-w-md">
          <Search className="w-4 h-4 text-[var(--text-muted)] absolute left-3.5 top-1/2 -translate-y-1/2" />
          <Input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder={t.rules.search}
            className="pl-10"
          />
        </div>
        <div className="flex items-center gap-2.5">
          <Badge tone="accent">
            {filtered.length} / {rules.length}
          </Badge>
          <Button variant="secondary" size="sm" onClick={load}>
            <RefreshCw className="w-3.5 h-3.5" />
          </Button>
        </div>
      </Card>

      {!loading && filtered.length === 0 ? (
        <EmptyState icon={<ListFilter className="w-6 h-6" />} message={t.rules.empty} />
      ) : (
        <Card padding="p-0" className="overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-left border-collapse text-sm">
              <thead>
                <tr className="border-b border-[var(--border-subtle)] text-xs text-[var(--text-muted)] bg-[var(--bg-tonal)]/50">
                  <th className="py-3 px-4 font-semibold w-14">#</th>
                  <th className="py-3 px-4 font-semibold">{t.rules.type}</th>
                  <th className="py-3 px-4 font-semibold">{t.rules.payload}</th>
                  <th className="py-3 px-4 font-semibold">{t.rules.proxy}</th>
                  <th className="py-3 px-4 font-semibold">{t.rules.hits}</th>
                  <th className="py-3 px-4 font-semibold text-right">{t.rules.status}</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)]">
                {filtered.slice(0, 500).map((rule) => {
                  const disabled = Boolean(rule.extra?.disabled);
                  const hits = rule.extra?.hitCount ?? 0;
                  return (
                    <tr
                      key={rule.index}
                      className={`hover:bg-[var(--bg-tonal)]/40 transition-colors ${
                        disabled ? 'opacity-50' : ''
                      }`}
                    >
                      <td className="py-2.5 px-4 font-mono text-xs text-[var(--text-muted)]">
                        {rule.index}
                      </td>
                      <td className="py-2.5 px-4">
                        <Badge tone="neutral">{rule.type}</Badge>
                      </td>
                      <td className="py-2.5 px-4 font-mono text-xs max-w-[340px] truncate">
                        {rule.payload || '—'}
                      </td>
                      <td className="py-2.5 px-4">
                        <Badge tone="accent">{rule.proxy}</Badge>
                      </td>
                      <td className="py-2.5 px-4 text-xs font-mono tabular-nums text-[var(--text-muted)]">
                        <span>{hits}</span>
                        {rule.extra?.hitAt && hits > 0 && (
                          <span className="ml-2 opacity-75">· {formatDate(rule.extra.hitAt)}</span>
                        )}
                      </td>
                      <td className="py-2.5 px-4 text-right">
                        <Switch
                          checked={!disabled}
                          onChange={() => handleToggle(rule)}
                          label={`Toggle rule ${rule.index}`}
                        />
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </Card>
      )}
    </div>
  );
}
