import { useEffect, useMemo, useState } from 'react';
import { Activity, Search, Trash2, X } from 'lucide-react';
import { api, buildWsUrl } from '../lib/api';
import type { ClashConnection, ClashConnectionsSnapshot } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { useLive } from '../context/LiveContext';
import { formatBytes, formatDate } from '../lib/format';
import { Badge, Button, Card, EmptyState, Input, SegmentedControl } from '../components/ui';

type SortKey = 'start' | 'download' | 'upload';

export function ConnectionsPage() {
  const { t } = useI18n();
  const toast = useToast();
  const { coreStatus } = useLive();

  const [snapshot, setSnapshot] = useState<ClashConnectionsSnapshot>({
    downloadTotal: 0,
    uploadTotal: 0,
    connections: [],
  });
  const [search, setSearch] = useState('');
  const [sortBy, setSortBy] = useState<SortKey>('start');

  useEffect(() => {
    if (!coreStatus?.running) return;
    let closed = false;
    let ws: WebSocket | null = null;
    let timer: number | undefined;

    const connect = () => {
      if (closed) return;
      ws = new WebSocket(buildWsUrl('/api/clash/connections'));
      ws.onmessage = (evt) => {
        try {
          const data = JSON.parse(evt.data) as ClashConnectionsSnapshot;
          setSnapshot({
            downloadTotal: data.downloadTotal ?? 0,
            uploadTotal: data.uploadTotal ?? 0,
            connections: data.connections ?? [],
          });
        } catch {
          // ignore
        }
      };
      ws.onclose = () => {
        if (!closed) timer = window.setTimeout(connect, 2500);
      };
    };

    connect();
    return () => {
      closed = true;
      if (timer) window.clearTimeout(timer);
      ws?.close();
    };
  }, [coreStatus?.running]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    const list = snapshot.connections.filter((c: ClashConnection) => {
      if (!q) return true;
      const host = c.metadata.host || c.metadata.destinationIP || '';
      return (
        host.toLowerCase().includes(q) ||
        c.metadata.sourceIP.toLowerCase().includes(q) ||
        c.rule.toLowerCase().includes(q) ||
        c.chains.join(' ').toLowerCase().includes(q)
      );
    });

    return [...list].sort((a, b) => {
      if (sortBy === 'download') return b.download - a.download;
      if (sortBy === 'upload') return b.upload - a.upload;
      return new Date(b.start).getTime() - new Date(a.start).getTime();
    });
  }, [snapshot.connections, search, sortBy]);

  const handleClose = async (id: string) => {
    try {
      await api.clashCloseConnection(id);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Close failed');
    }
  };

  const handleCloseAll = async () => {
    try {
      await api.clashCloseAllConnections();
      toast.success(t.connections.closeAll);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Close all failed');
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
            placeholder={t.connections.search}
            className="pl-10"
          />
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <div className="text-xs font-mono tabular-nums text-[var(--text-muted)] flex items-center gap-3">
            <span>↑ {formatBytes(snapshot.uploadTotal)}</span>
            <span>↓ {formatBytes(snapshot.downloadTotal)}</span>
            <Badge tone="accent">{filtered.length}</Badge>
          </div>
          <SegmentedControl
            value={sortBy}
            onChange={setSortBy}
            options={[
              { value: 'start', label: t.connections.sortStart },
              { value: 'download', label: t.connections.sortDownload },
              { value: 'upload', label: t.connections.sortUpload },
            ]}
          />
          <Button variant="danger" size="sm" onClick={handleCloseAll}>
            <Trash2 className="w-3.5 h-3.5" />
            {t.connections.closeAll}
          </Button>
        </div>
      </Card>

      {filtered.length === 0 ? (
        <EmptyState icon={<Activity className="w-6 h-6" />} message={t.connections.empty} />
      ) : (
        <Card padding="p-0" className="overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-left border-collapse text-sm">
              <thead>
                <tr className="border-b border-[var(--border-subtle)] text-xs text-[var(--text-muted)] bg-[var(--bg-tonal)]/50">
                  <th className="py-3 px-4 font-semibold">{t.connections.host}</th>
                  <th className="py-3 px-4 font-semibold">{t.connections.network}</th>
                  <th className="py-3 px-4 font-semibold">{t.connections.chains}</th>
                  <th className="py-3 px-4 font-semibold">{t.connections.rule}</th>
                  <th className="py-3 px-4 font-semibold">{t.connections.traffic}</th>
                  <th className="py-3 px-4 font-semibold">{t.connections.start}</th>
                  <th className="py-3 px-4 w-12" />
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)]">
                {filtered.map((conn) => {
                  const target = conn.metadata.host || conn.metadata.destinationIP;
                  return (
                    <tr key={conn.id} className="hover:bg-[var(--bg-tonal)]/40 transition-colors">
                      <td className="py-3 px-4 max-w-[280px]">
                        <div className="font-medium font-mono text-xs truncate">
                          {target}:{conn.metadata.destinationPort}
                        </div>
                        <div className="text-[11px] font-mono text-[var(--text-muted)] truncate">
                          {conn.metadata.sourceIP}:{conn.metadata.sourcePort}
                        </div>
                      </td>
                      <td className="py-3 px-4">
                        <Badge tone="neutral">
                          {conn.metadata.network.toUpperCase()} · {conn.metadata.type}
                        </Badge>
                      </td>
                      <td className="py-3 px-4 max-w-[220px]">
                        <div className="text-xs truncate">{[...conn.chains].reverse().join(' → ')}</div>
                      </td>
                      <td className="py-3 px-4 max-w-[200px]">
                        <div className="text-xs font-mono truncate">
                          {conn.rule}
                          {conn.rulePayload ? `(${conn.rulePayload})` : ''}
                        </div>
                      </td>
                      <td className="py-3 px-4 font-mono tabular-nums text-xs whitespace-nowrap">
                        <span className="text-emerald-600 dark:text-emerald-400">
                          ↑ {formatBytes(conn.upload)}
                        </span>
                        <span className="mx-1.5 text-[var(--text-muted)]">/</span>
                        <span className="text-[var(--accent-text)]">
                          ↓ {formatBytes(conn.download)}
                        </span>
                      </td>
                      <td className="py-3 px-4 text-xs text-[var(--text-muted)] whitespace-nowrap font-mono">
                        {formatDate(conn.start)}
                      </td>
                      <td className="py-3 px-4 text-right">
                        <button
                          type="button"
                          onClick={() => handleClose(conn.id)}
                          className="p-1.5 rounded-lg text-[var(--text-muted)] hover:text-rose-500 hover:bg-rose-500/10"
                          aria-label="Close connection"
                        >
                          <X className="w-4 h-4" />
                        </button>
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
