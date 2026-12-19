import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  AlertCircle,
  Check,
  ChevronDown,
  ChevronUp,
  Gauge,
  Globe2,
  Loader2,
  RefreshCw,
  Search,
  Zap,
} from 'lucide-react';
import { api, ApiError } from '../lib/api';
import type { ClashProxy, ClashProvidersProxiesResponse } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { latencyTone, formatDate } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, SegmentedControl } from '../components/ui';

const GROUP_TYPES = new Set(['Selector', 'URLTest', 'Fallback', 'LoadBalance', 'Smart']);

type SortKey = 'default' | 'latency' | 'name';

interface ProviderInfo {
  name: string;
  type: string;
  vehicleType: string;
  nodeCount: number;
  updatedAt?: string;
}

function latencySortRank(delay?: number): number {
  if (typeof delay === 'number' && delay > 0) return delay;
  if (delay === -1) return Number.MAX_SAFE_INTEGER;
  return Number.MAX_SAFE_INTEGER - 1;
}

interface LatencyButtonProps {
  delay?: number;
  testing: boolean;
  testingLabel: string;
  timeoutLabel: string;
  testTitle: string;
  onTest: (e: React.MouseEvent) => void;
}

function LatencyButton({
  delay,
  testing,
  testingLabel,
  timeoutLabel,
  testTitle,
  onTest,
}: LatencyButtonProps) {
  const isTimeout = !testing && delay === -1;
  const hasDelay = !testing && typeof delay === 'number' && delay > 0;
  const tone = latencyTone(delay);
  const stateClass = testing
    ? 'bg-[var(--accent-soft)] text-[var(--accent-text)] cursor-wait'
    : isTimeout
      ? 'bg-rose-500/10 text-rose-600 dark:text-rose-400 hover:bg-rose-500/18'
      : tone === 'good'
        ? 'text-emerald-600 dark:text-emerald-400 hover:bg-[var(--bg-tonal)]'
        : tone === 'warn'
          ? 'text-amber-600 dark:text-amber-400 hover:bg-[var(--bg-tonal)]'
          : tone === 'bad'
            ? 'text-rose-600 dark:text-rose-400 hover:bg-[var(--bg-tonal)]'
            : 'text-[var(--text-muted)] hover:bg-[var(--bg-tonal)]';

  return (
    <span className="inline-flex shrink-0" onClick={(e) => e.stopPropagation()}>
      <button
        type="button"
        disabled={testing}
        aria-busy={testing}
        onClick={(e) => {
          e.stopPropagation();
          if (!testing) onTest(e);
        }}
        className={`inline-flex items-center gap-1 text-xs font-mono tabular-nums px-2 py-1 rounded-lg transition-colors whitespace-nowrap ${stateClass}`}
        title={testing ? testingLabel : testTitle}
      >
        {testing ? (
          <>
            <Loader2 className="w-3.5 h-3.5 animate-spin shrink-0" />
            <span className="animate-pulse font-sans">{testingLabel}</span>
          </>
        ) : isTimeout ? (
          <>
            <AlertCircle className="w-3.5 h-3.5 shrink-0" />
            <span className="font-sans font-medium">{timeoutLabel}</span>
          </>
        ) : (
          <>
            <Gauge className="w-3.5 h-3.5 shrink-0" />
            <span>{hasDelay ? `${delay} ms` : '—'}</span>
          </>
        )}
      </button>
    </span>
  );
}

export function ProxiesPage() {
  const { t } = useI18n();
  const toast = useToast();

  const [proxies, setProxies] = useState<Record<string, ClashProxy>>({});
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [providersOpen, setProvidersOpen] = useState(false);
  const [updatingProvider, setUpdatingProvider] = useState<string | null>(null);
  const [updatingAll, setUpdatingAll] = useState(false);
  const [selectedGroup, setSelectedGroup] = useState<string>('');
  const [search, setSearch] = useState('');
  const [sortBy, setSortBy] = useState<SortKey>('default');
  const [testingGroupName, setTestingGroupName] = useState<string | null>(null);
  const [testingGroupNodes, setTestingGroupNodes] = useState<Set<string>>(() => new Set());
  const [testingNodes, setTestingNodes] = useState<Set<string>>(() => new Set());
  const [delays, setDelays] = useState<Record<string, number>>({});
  const [loading, setLoading] = useState(true);

  const testingGroup = testingGroupName !== null;

  const isNodeTesting = useCallback(
    (nodeName: string) => testingNodes.has(nodeName) || testingGroupNodes.has(nodeName),
    [testingNodes, testingGroupNodes],
  );

  const collectDelays = useCallback(
    (map: Record<string, ClashProxy>, overrides?: Record<string, number>) => {
      const freshDelays: Record<string, number> = {};
      Object.values(map).forEach((p) => {
        if (p.history && p.history.length > 0) {
          const last = p.history[p.history.length - 1];
          freshDelays[p.name] = last.delay > 0 ? last.delay : -1;
        }
      });
      setDelays((prev) => ({ ...prev, ...freshDelays, ...(overrides ?? {}) }));
    },
    [],
  );

  const loadProviders = useCallback(async () => {
    try {
      const res: ClashProvidersProxiesResponse = await api.clashProvidersProxies();
      const list: ProviderInfo[] = Object.entries(res.providers || {})
        .filter(([, p]) => p.vehicleType === 'HTTP' || p.vehicleType === 'File')
        .map(([name, p]) => ({
          name,
          type: p.type,
          vehicleType: p.vehicleType,
          nodeCount: p.proxies?.length ?? 0,
          updatedAt: p.updatedAt,
        }));
      setProviders(list);
    } catch {
      // Core without provider support or stopped — keep empty.
      setProviders([]);
    }
  }, []);

  const loadProxies = useCallback(
    async (overrideDelays?: Record<string, number>) => {
      try {
        const res = await api.clashProxies();
        const map = res.proxies || {};
        setProxies(map);
        collectDelays(map, overrideDelays);
      } catch {
        // core might be stopped
        if (overrideDelays) {
          setDelays((prev) => ({ ...prev, ...overrideDelays }));
        }
      } finally {
        setLoading(false);
      }
    },
    [collectDelays],
  );

  useEffect(() => {
    loadProxies();
    loadProviders();
  }, [loadProxies, loadProviders]);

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
      return [...list].sort((a, b) => latencySortRank(delays[a.name]) - latencySortRank(delays[b.name]));
    }
    return list;
  }, [activeGroup, proxies, search, sortBy, delays]);

  const providerNodes = useMemo(() => {
    // Nodes delivered by proxy-providers, shown when the providers section is
    // expanded so every imported node is visible even if not referenced by any
    // proxy-group. The core annotates these nodes with "provider-name".
    const q = search.trim().toLowerCase();
    const extra = Object.values(proxies).filter((n) => n.provider || n['provider-name']);
    return extra.filter((n) => {
      if (!q) return true;
      return n.name.toLowerCase().includes(q) || n.type.toLowerCase().includes(q);
    });
  }, [proxies, search]);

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
    if (testingNodes.has(nodeName) || testingGroupNodes.has(nodeName)) return;
    setTestingNodes((prev) => {
      const next = new Set(prev);
      next.add(nodeName);
      return next;
    });
    try {
      const res = await api.clashProxyDelay(nodeName);
      const delay = typeof res?.delay === 'number' && res.delay > 0 ? res.delay : -1;
      setDelays((prev) => ({ ...prev, [nodeName]: delay }));
    } catch {
      setDelays((prev) => ({ ...prev, [nodeName]: -1 }));
    } finally {
      setTestingNodes((prev) => {
        if (!prev.has(nodeName)) return prev;
        const next = new Set(prev);
        next.delete(nodeName);
        return next;
      });
    }
  };

  const handleTestGroup = async () => {
    if (!activeGroup || testingGroup) return;
    const groupName = activeGroup.name;
    const memberNames = activeGroup.all ? [...activeGroup.all] : [];
    setTestingGroupName(groupName);
    setTestingGroupNodes(new Set(memberNames));
    try {
      const res = await api.clashGroupDelay(groupName);
      const groupResults: Record<string, number> = {};
      for (const name of memberNames) {
        const d = res?.[name];
        groupResults[name] = typeof d === 'number' && d > 0 ? d : -1;
      }
      if (res) {
        for (const [name, d] of Object.entries(res)) {
          if (typeof d === 'number' && d > 0) {
            groupResults[name] = d;
          } else if (!(name in groupResults)) {
            groupResults[name] = -1;
          }
        }
      }
      await loadProxies(groupResults);
    } catch (err) {
      if (err instanceof ApiError && (err.status === 504 || err.status === 408)) {
        const timeoutResults: Record<string, number> = {};
        for (const name of memberNames) {
          timeoutResults[name] = -1;
        }
        await loadProxies(timeoutResults);
      }
      toast.error(err instanceof Error ? err.message : 'Group test failed');
    } finally {
      setTestingGroupName(null);
      setTestingGroupNodes(new Set());
    }
  };

  const handleUpdateProvider = async (name: string) => {
    setUpdatingProvider(name);
    try {
      await api.clashUpdateProvider(name);
      toast.success(`${t.proxies.providerUpdated}: ${name}`);
      await loadProviders();
      await loadProxies();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Provider update failed');
    } finally {
      setUpdatingProvider(null);
    }
  };

  const handleUpdateAllProviders = async () => {
    if (providers.length === 0) return;
    setUpdatingAll(true);
    try {
      await Promise.all(providers.map((p) => api.clashUpdateProvider(p.name)));
      toast.success(t.proxies.providerUpdatedAll);
      await loadProviders();
      await loadProxies();
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Provider update failed');
    } finally {
      setUpdatingAll(false);
    }
  };

  if (!loading && groups.length === 0 && providers.length === 0) {
    return <EmptyState icon={<Globe2 className="w-6 h-6" />} message={t.proxies.empty} />;
  }

  return (
    <div className="space-y-5">
      {/* Provider Bar */}
      {providers.length > 0 && (
        <Card padding="p-4" className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2.5">
              <span className="text-sm font-semibold">{t.proxies.providers}</span>
              <Badge tone="neutral">{providers.length}</Badge>
            </div>
            <div className="flex items-center gap-2">
              <Button
                variant="secondary"
                size="sm"
                disabled={updatingAll}
                onClick={handleUpdateAllProviders}
                title={t.proxies.providerUpdatedAll}
              >
                <RefreshCw className={`w-3.5 h-3.5 ${updatingAll ? 'animate-spin' : ''}`} />
                {updatingAll ? t.proxies.providerUpdating : t.proxies.providerUpdate}
              </Button>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setProvidersOpen((v) => !v)}
                aria-expanded={providersOpen}
              >
                {providersOpen ? (
                  <ChevronUp className="w-3.5 h-3.5" />
                ) : (
                  <ChevronDown className="w-3.5 h-3.5" />
                )}
                {providersOpen ? t.proxies.collapse : t.proxies.expand}
              </Button>
            </div>
          </div>

          <div className="flex flex-wrap gap-2">
            {providers.map((p) => (
              <div
                key={p.name}
                className="fl-tonal px-3 py-2 flex items-center gap-2.5 rounded-xl max-w-full"
              >
                <div className="min-w-0">
                  <div className="text-sm font-medium truncate max-w-[220px]" title={p.name}>
                    {p.name}
                  </div>
                  <div className="text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
                    <span>{p.nodeCount} {t.proxies.providerNodes}</span>
                    {p.updatedAt && (
                      <span>
                        · {t.proxies.providerUpdatedAt} {formatDate(p.updatedAt)}
                      </span>
                    )}
                  </div>
                </div>
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={updatingProvider === p.name || updatingAll}
                  onClick={() => handleUpdateProvider(p.name)}
                  aria-label={`${t.proxies.providerUpdate} ${p.name}`}
                >
                  <RefreshCw
                    className={`w-3.5 h-3.5 ${updatingProvider === p.name ? 'animate-spin' : ''}`}
                  />
                </Button>
              </div>
            ))}
          </div>

          {/* Nodes only reachable via providers (not referenced by any group) */}
          {providersOpen && providerNodes.length > 0 && (
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-3 pt-1">
              {providerNodes.map((node) => {
                const delay = delays[node.name];
                const testing = isNodeTesting(node.name);
                return (
                  <div
                    key={node.name}
                    className={`fl-card p-4 transition-all duration-150 flex flex-col justify-between gap-3 ${
                      testing
                        ? 'border-[var(--accent)]/45 bg-[var(--accent-soft)]/10'
                        : 'opacity-90 hover:border-[var(--border-strong)]'
                    }`}
                  >
                    <div className="font-semibold text-sm leading-snug break-words line-clamp-2">
                      {node.name}
                    </div>
                    <div className="flex items-center justify-between gap-2 pt-1">
                      <div className="flex items-center gap-1.5 min-w-0 flex-wrap">
                        <Badge tone="neutral">{node.type}</Badge>
                        {(node.provider || node['provider-name']) && (
                          <Badge tone="neutral">{node.provider || node['provider-name']}</Badge>
                        )}
                        {node.udp && <Badge tone="neutral">UDP</Badge>}
                      </div>
                      <LatencyButton
                        delay={delay}
                        testing={testing}
                        testingLabel={t.proxies.testing}
                        timeoutLabel={t.proxies.timeout}
                        testTitle={t.proxies.testNode}
                        onTest={(e) => handleTestNode(node.name, e)}
                      />
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </Card>
      )}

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

      {activeGroup && (
        <>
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
              <div className="hidden md:flex items-center gap-2 text-xs text-[var(--text-muted)]">
                <Badge tone="accent">{activeGroup.type}</Badge>
                {activeGroup.now && (
                  <span className="font-medium text-[var(--text-primary)]">{activeGroup.now}</span>
                )}
                {activeGroup.fixed && <Badge tone="warn">{t.proxies.fixed}</Badge>}
              </div>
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
                {testingGroup ? (
                  <Loader2 className="w-3.5 h-3.5 animate-spin" />
                ) : (
                  <Zap className="w-3.5 h-3.5" />
                )}
                {testingGroup ? t.proxies.testing : t.proxies.testGroup}
              </Button>
              <Button variant="secondary" size="sm" onClick={() => void loadProxies()} aria-label="Refresh proxies">
                <RefreshCw className="w-3.5 h-3.5" />
              </Button>
            </div>
          </Card>

          {/* Node Grid */}
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-3.5">
            {nodes.map((node) => {
              const isSelected = activeGroup?.now === node.name;
              const delay = delays[node.name];
              const testing = isNodeTesting(node.name);
              const selectable = GROUP_TYPES.has(activeGroup.type) || activeGroup.name === 'GLOBAL';

              return (
                <div
                  key={node.name}
                  role={selectable ? 'button' : undefined}
                  tabIndex={selectable ? 0 : undefined}
                  onClick={() => selectable && handleSelect(activeGroup.name, node.name)}
                  onKeyDown={(e) => {
                    if (selectable && (e.key === 'Enter' || e.key === ' ')) {
                      e.preventDefault();
                      handleSelect(activeGroup.name, node.name);
                    }
                  }}
                  className={`fl-card p-4 transition-all duration-150 flex flex-col justify-between gap-3 ${
                    selectable ? 'cursor-pointer' : ''
                  } ${
                    isSelected
                      ? 'ring-2 ring-[var(--accent)] bg-[var(--accent-soft)]/35'
                      : testing
                        ? 'border-[var(--accent)]/45 bg-[var(--accent-soft)]/10'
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
                    <div className="flex items-center gap-1.5 min-w-0 flex-wrap">
                      <Badge tone="neutral">{node.type}</Badge>
                      {node.udp && <Badge tone="neutral">UDP</Badge>}
                    </div>

                    <LatencyButton
                      delay={delay}
                      testing={testing}
                      testingLabel={t.proxies.testing}
                      timeoutLabel={t.proxies.timeout}
                      testTitle={t.proxies.testNode}
                      onTest={(e) => handleTestNode(node.name, e)}
                    />
                  </div>
                </div>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}
