import { useCallback, useEffect, useMemo, useState } from 'react';
import { Check, Gauge, Globe2, RefreshCw, Search, Zap } from 'lucide-react';
import { api } from '../lib/api';
import type { ClashProxy } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { latencyTone } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, SegmentedControl } from '../components/ui';

const GROUP_TYPES = new Set(['Selector', 'URLTest', 'Fallback', 'LoadBalance', 'Smart']);

type SortKey = 'default' | 'latency' | 'name';

export function ProxiesPage() {
  const { t } = useI18n();
  const toast = useToast();

  const [proxies, setProxies] = useState<Record<string, ClashProxy>>({});
  const [selectedGroup, setSelectedGroup] = useState<string>('');
  const [search, setSearch] = useState('');
  const [sortBy, setSortBy] = useState<SortKey>('default');
  const [testingGroup, setTestingGroup] = useState(false);
  const [testingNode, setTestingNode] = useState<string | null>(null);
  const [delays, setDelays] = useState<Record<string, number>>({});
  const [loading, setLoading] = useState(true);

  const loadProxies = useCallback(async () => {
    try {
      const res = await api.clashProxies();
      const map = res.proxies || {};
      setProxies(map);
      const initialDelays: Record<string, number> = {};
      Object.values(map).forEach((p) => {
        const last = p.history?.[p.history.length - 1];
        if (last && last.delay > 0) initialDelays[p.name] = last.delay;
      });
      setDelays((prev) => ({ ...initialDelays, ...prev }));
    } catch {
      // core might be stopped
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadProxies();
  }, [loadProxies]);

  const groups = useMemo(() => {
    const list = Object.values(proxies).filter(
      (p) => Array.isArray(p.all) && p.all.length > 0 && (GROUP_TYPES.has(p.type) || p.name === 'GLOBAL'),
    );
    // Keep GLOBAL at end unless it's the only group
    return list.sort((a, b) => {
      if (a.name === 'GLOBAL') return 1;
      if (b.name === 'GLOBAL') return -1;
      return 0;
    });
  }, [proxies]);

  useEffect(() => {
    if (groups.length > 0 && (!selectedGroup || !proxies[selectedGroup])) {
      setSelectedGroup(groups[0].name);
    }
  }, [groups, selectedGroup, proxies]);

  const activeGroup = proxies[selectedGroup];

  const nodes = useMemo(() => {
    if (!activeGroup?.all) return [];
    const q = search.trim().toLowerCase();
    const list = activeGroup.all
      .map((name) => proxies[name] || ({ name, type: 'Unknown' } as ClashProxy))
      .filter((n) => {
        if (!q) return true;
        return n.name.toLowerCase().includes(q) || n.type.toLowerCase().includes(q);
      });

    if (sortBy === 'name') {
      return [...list].sort((a, b) => a.name.localeCompare(b.name));
    }
    if (sortBy === 'latency') {
      return [...list].sort((a, b) => {
        const da = delays[a.name] || 999999;
        const db = delays[b.name] || 999999;
        return da - db;
      });
    }
    return list;
  }, [activeGroup, proxies, search, sortBy, delays]);

  const handleSelect = async (groupName: string, nodeName: string) => {
    try {
      await api.clashSelectProxy(groupName, nodeName);
      setProxies((prev) => ({
        ...prev,
        [groupName]: { ...prev[groupName], now: nodeName },
      }));
      toast.success(`${t.proxies.switched}: ${nodeName}`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Switch failed');
    }
  };

  const handleTestNode = async (nodeName: string, e: React.MouseEvent) => {
    e.stopPropagation();
    setTestingNode(nodeName);
    try {
      const res = await api.clashProxyDelay(nodeName);
      setDelays((prev) => ({ ...prev, [nodeName]: res.delay }));
    } catch {
      setDelays((prev) => ({ ...prev, [nodeName]: -1 }));
    } finally {
      setTestingNode(null);
    }
  };

  const handleTestGroup = async () => {
    if (!activeGroup) return;
    setTestingGroup(true);
    try {
      const res = await api.clashGroupDelay(activeGroup.name);
      setDelays((prev) => ({ ...prev, ...res }));
      await loadProxies();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Group test failed');
    } finally {
      setTestingGroup(false);
    }
  };

  if (!loading && groups.length === 0) {
    return <EmptyState icon={<Globe2 className="w-6 h-6" />} message={t.proxies.empty} />;
  }

  return (
    <div className="space-y-5">
      {/* Group Pill Bar */}
      <div className="flex items-center gap-2 overflow-x-auto pb-1">
        {groups.map((g) => {
          const active = g.name === selectedGroup;
          return (
            <button
              key={g.name}
              type="button"
              onClick={() => setSelectedGroup(g.name)}
              className={`px-4 py-2 rounded-2xl text-sm font-medium whitespace-nowrap transition-all border ${
                active
                  ? 'bg-[var(--accent)] text-white border-transparent shadow-sm shadow-indigo-500/20'
                  : 'bg-[var(--bg-surface)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:text-[var(--text-primary)]'
              }`}
            >
              <span>{g.name}</span>
              <span className={`ml-2 text-xs ${active ? 'text-white/80' : 'text-[var(--text-muted)]'}`}>
                {g.all?.length ?? 0}
              </span>
            </button>
          );
        })}
      </div>

      {/* Controls Bar */}
      <Card padding="p-4" className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3 flex-1 min-w-[220px]">
          <div className="relative flex-1 max-w-sm">
            <Search className="w-4 h-4 text-[var(--text-muted)] absolute left-3.5 top-1/2 -translate-y-1/2" />
            <Input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder={t.proxies.search}
              className="pl-10"
            />
          </div>
          {activeGroup && (
            <div className="hidden md:flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <Badge tone="accent">{activeGroup.type}</Badge>
              {activeGroup.now && <span className="font-medium text-[var(--text-primary)]">{activeGroup.now}</span>}
              {activeGroup.fixed && <Badge tone="warn">{t.proxies.fixed}</Badge>}
            </div>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <SegmentedControl
            value={sortBy}
            onChange={setSortBy}
            options={[
              { value: 'default', label: t.proxies.sortDefault },
              { value: 'latency', label: t.proxies.sortLatency },
              { value: 'name', label: t.proxies.sortName },
            ]}
          />
          <Button variant="primary" size="sm" disabled={testingGroup} onClick={handleTestGroup}>
            <Zap className={`w-3.5 h-3.5 ${testingGroup ? 'animate-pulse' : ''}`} />
            {testingGroup ? t.proxies.testing : t.proxies.testGroup}
          </Button>
          <Button variant="secondary" size="sm" onClick={loadProxies} aria-label="Refresh proxies">
            <RefreshCw className="w-3.5 h-3.5" />
          </Button>
        </div>
      </Card>

      {/* Node Grid */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-3.5">
        {nodes.map((node) => {
          const isSelected = activeGroup?.now === node.name;
          const delay = delays[node.name];
          const tone = latencyTone(delay);
          const toneClass =
            tone === 'good'
              ? 'text-emerald-600 dark:text-emerald-400'
              : tone === 'warn'
                ? 'text-amber-600 dark:text-amber-400'
                : tone === 'bad'
                  ? 'text-rose-600 dark:text-rose-400'
                  : 'text-[var(--text-muted)]';

          return (
            <div
              key={node.name}
              role="button"
              tabIndex={0}
              onClick={() => activeGroup && handleSelect(activeGroup.name, node.name)}
              onKeyDown={(e) => {
                if ((e.key === 'Enter' || e.key === ' ') && activeGroup) {
                  e.preventDefault();
                  handleSelect(activeGroup.name, node.name);
                }
              }}
              className={`fl-card p-4 transition-all duration-150 flex flex-col justify-between gap-3 cursor-pointer ${
                isSelected
                  ? 'ring-2 ring-[var(--accent)] bg-[var(--accent-soft)]/35'
                  : 'hover:border-[var(--border-strong)]'
              }`}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="font-semibold text-sm leading-snug break-words line-clamp-2">
                  {node.name}
                </div>
                {isSelected && (
                  <span className="w-5 h-5 rounded-full bg-[var(--accent)] text-white flex items-center justify-center shrink-0">
                    <Check className="w-3 h-3" />
                  </span>
                )}
              </div>

              <div className="flex items-center justify-between gap-2 pt-1">
                <div className="flex items-center gap-1.5">
                  <Badge tone="neutral">{node.type}</Badge>
                  {node.udp && <Badge tone="neutral">UDP</Badge>}
                </div>

                <button
                  type="button"
                  onClick={(e) => handleTestNode(node.name, e)}
                  className={`inline-flex items-center gap-1 text-xs font-mono tabular-nums px-2 py-1 rounded-lg hover:bg-[var(--bg-tonal)] ${toneClass}`}
                  title="Test latency"
                >
                  <Gauge className={`w-3 h-3 ${testingNode === node.name ? 'animate-spin' : ''}`} />
                  {delay === -1
                    ? t.proxies.timeout
                    : delay && delay > 0
                      ? `${delay} ms`
                      : '—'}
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
