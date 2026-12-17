import { useEffect, useMemo, useRef, useState } from 'react';
import { Download, Pause, Play, ScrollText, Search, Terminal, Trash2 } from 'lucide-react';
import { api, buildWsUrl } from '../lib/api';
import type { ClashLogEntry } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useLive } from '../context/LiveContext';
import { Badge, Button, Card, EmptyState, Input, Modal } from '../components/ui';

export function LogsPage() {
  const { t } = useI18n();
  const { coreStatus } = useLive();

  const [logs, setLogs] = useState<ClashLogEntry[]>([]);
  const [level, setLevel] = useState<string>('info');
  const [filterLevel, setFilterLevel] = useState<string>('all');
  const [search, setSearch] = useState('');
  const [paused, setPaused] = useState(false);
  const [processLogs, setProcessLogs] = useState<string[] | null>(null);

  const pausedRef = useRef(false);
  pausedRef.current = paused;
  const seqRef = useRef(1);

  useEffect(() => {
    if (!coreStatus?.running) return;
    let closed = false;
    let ws: WebSocket | null = null;
    let timer: number | undefined;

    const connect = () => {
      if (closed) return;
      ws = new WebSocket(buildWsUrl(`/api/clash/logs?level=${encodeURIComponent(level)}`));
      ws.onmessage = (evt) => {
        if (pausedRef.current) return;
        try {
          const data = JSON.parse(evt.data) as { type?: string; payload?: string };
          const entry: ClashLogEntry = {
            id: seqRef.current++,
            type: (data.type || 'info').toLowerCase(),
            payload: data.payload || '',
            time: new Date().toLocaleTimeString(),
          };
          setLogs((prev) => [entry, ...prev].slice(0, 500));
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
  }, [coreStatus?.running, level]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return logs.filter((l) => {
      if (filterLevel !== 'all' && l.type !== filterLevel) return false;
      if (q && !l.payload.toLowerCase().includes(q)) return false;
      return true;
    });
  }, [logs, filterLevel, search]);

  const handleExport = () => {
    const text = filtered.map((l) => `[${l.time}] [${l.type.toUpperCase()}] ${l.payload}`).join('\n');
    const blob = new Blob([text], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `concord-logs-${Date.now()}.log`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleOpenProcessLogs = async () => {
    try {
      const res = await api.coreLogs();
      setProcessLogs(res.lines ?? []);
    } catch {
      setProcessLogs([]);
    }
  };

  const levelTone = (lvl: string) => {
    if (lvl === 'error') return 'danger' as const;
    if (lvl === 'warning') return 'warn' as const;
    if (lvl === 'debug') return 'neutral' as const;
    return 'accent' as const;
  };

  return (
    <div className="space-y-5">
      <Card padding="p-4" className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2.5 flex-1 min-w-[240px]">
          <div className="relative flex-1 max-w-sm">
            <Search className="w-4 h-4 text-[var(--text-muted)] absolute left-3.5 top-1/2 -translate-y-1/2" />
            <Input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder={t.logs.search}
              className="pl-10"
            />
          </div>
          <select
            value={level}
            onChange={(e) => setLevel(e.target.value)}
            aria-label="Stream log level"
            className="px-3 py-2 rounded-xl text-xs font-medium bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
          >
            <option value="debug">Stream: DEBUG</option>
            <option value="info">Stream: INFO</option>
            <option value="warning">Stream: WARNING</option>
            <option value="error">Stream: ERROR</option>
          </select>
          <select
            value={filterLevel}
            onChange={(e) => setFilterLevel(e.target.value)}
            aria-label="Filter log level"
            className="px-3 py-2 rounded-xl text-xs font-medium bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
          >
            <option value="all">{t.logs.levelAll}</option>
            <option value="error">ERROR</option>
            <option value="warning">WARNING</option>
            <option value="info">INFO</option>
            <option value="debug">DEBUG</option>
          </select>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button variant="secondary" size="sm" onClick={() => setPaused((p) => !p)}>
            {paused ? <Play className="w-3.5 h-3.5" /> : <Pause className="w-3.5 h-3.5" />}
            {paused ? t.logs.resume : t.logs.pause}
          </Button>
          <Button variant="secondary" size="sm" onClick={handleOpenProcessLogs}>
            <Terminal className="w-3.5 h-3.5" />
            {t.logs.coreProcessLogs}
          </Button>
          <Button variant="secondary" size="sm" onClick={handleExport}>
            <Download className="w-3.5 h-3.5" />
            {t.logs.export}
          </Button>
          <Button variant="ghost" size="sm" onClick={() => setLogs([])}>
            <Trash2 className="w-3.5 h-3.5" />
            {t.logs.clear}
          </Button>
        </div>
      </Card>

      {filtered.length === 0 ? (
        <EmptyState icon={<ScrollText className="w-6 h-6" />} message={t.logs.empty} />
      ) : (
        <Card padding="p-3" className="font-mono text-xs space-y-1.5 max-h-[68vh] overflow-y-auto">
          {filtered.map((entry) => (
            <div
              key={entry.id}
              className="flex items-start gap-2.5 px-2.5 py-1.5 rounded-xl hover:bg-[var(--bg-tonal)]/60"
            >
              <span className="text-[var(--text-muted)] shrink-0 tabular-nums">{entry.time}</span>
              <Badge tone={levelTone(entry.type)} className="uppercase text-[10px]">
                {entry.type}
              </Badge>
              <span className="text-[var(--text-primary)] break-all leading-relaxed">
                {entry.payload}
              </span>
            </div>
          ))}
        </Card>
      )}

      <Modal
        open={processLogs !== null}
        onClose={() => setProcessLogs(null)}
        title={t.logs.coreProcessLogs}
        width="max-w-4xl"
        footer={<Button onClick={() => setProcessLogs(null)}>{t.profiles.cancel}</Button>}
      >
        <pre className="text-xs font-mono bg-[var(--bg-tonal)] p-4 rounded-2xl overflow-x-auto max-h-[60vh] leading-relaxed whitespace-pre-wrap">
          {processLogs && processLogs.length > 0 ? processLogs.join('\n') : '(empty)'}
        </pre>
      </Modal>
    </div>
  );
}
