import React, { createContext, useCallback, useContext, useEffect, useRef, useState } from 'react';
import { api, buildWsUrl } from '../lib/api';
import type { ClashConfigs, CoreStatus, TrafficPoint } from '../types/api';

interface LiveContextValue {
  coreStatus: CoreStatus | null;
  clashConfigs: ClashConfigs | null;
  traffic: TrafficPoint[];
  currentUp: number;
  currentDown: number;
  memoryBytes: number;
  connectionCount: number;
  rulesCount: number;
  uploadTotal: number;
  downloadTotal: number;
  refreshCore: () => Promise<void>;
}

const LiveContext = createContext<LiveContextValue | null>(null);

const MAX_POINTS = 45;

export function LiveProvider({ enabled, children }: { enabled: boolean; children: React.ReactNode }) {
  const [coreStatus, setCoreStatus] = useState<CoreStatus | null>(null);
  const [clashConfigs, setClashConfigs] = useState<ClashConfigs | null>(null);
  const [traffic, setTraffic] = useState<TrafficPoint[]>(() =>
    Array.from({ length: MAX_POINTS }, (_, i) => ({
      up: 0,
      down: 0,
      ts: Date.now() - (MAX_POINTS - i) * 1000,
    })),
  );
  const [currentUp, setCurrentUp] = useState(0);
  const [currentDown, setCurrentDown] = useState(0);
  const [memoryBytes, setMemoryBytes] = useState(0);
  const [connectionCount, setConnectionCount] = useState(0);
  const [rulesCount, setRulesCount] = useState(0);
  const [uploadTotal, setUploadTotal] = useState(0);
  const [downloadTotal, setDownloadTotal] = useState(0);

  const runningRef = useRef(false);

  const refreshCore = useCallback(async () => {
    if (!enabled) return;
    try {
      const st = await api.coreStatus();
      setCoreStatus(st);
      runningRef.current = st.running;
      if (st.memoryRssBytes > 0) {
        setMemoryBytes((prev) => (prev === 0 ? st.memoryRssBytes : prev));
      }
      if (st.running) {
        const [cfg, rules] = await Promise.allSettled([api.clashConfigs(), api.clashRules()]);
        if (cfg.status === 'fulfilled') setClashConfigs(cfg.value);
        if (rules.status === 'fulfilled') setRulesCount(rules.value.rules?.length ?? 0);
      }
    } catch {
      // ignore transient errors while reconnecting
    }
  }, [enabled]);

  useEffect(() => {
    if (!enabled) return;
    refreshCore();
    const timer = window.setInterval(refreshCore, 5000);
    return () => window.clearInterval(timer);
  }, [enabled, refreshCore]);

  // Traffic WS
  useEffect(() => {
    if (!enabled || !coreStatus?.running) return;
    let closed = false;
    let ws: WebSocket | null = null;
    let retryTimer: number | undefined;

    const connect = () => {
      if (closed) return;
      ws = new WebSocket(buildWsUrl('/api/clash/traffic'));
      ws.onmessage = (evt) => {
        try {
          const data = JSON.parse(evt.data) as { up?: number; down?: number };
          const up = data.up ?? 0;
          const down = data.down ?? 0;
          setCurrentUp(up);
          setCurrentDown(down);
          setTraffic((prev) => [...prev.slice(-(MAX_POINTS - 1)), { up, down, ts: Date.now() }]);
        } catch {
          // ignore malformed frames
        }
      };
      ws.onclose = () => {
        if (!closed) {
          retryTimer = window.setTimeout(connect, 2500);
        }
      };
    };

    connect();
    return () => {
      closed = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      ws?.close();
    };
  }, [enabled, coreStatus?.running]);

  // Memory WS
  useEffect(() => {
    if (!enabled || !coreStatus?.running) return;
    let closed = false;
    let ws: WebSocket | null = null;
    let retryTimer: number | undefined;

    const connect = () => {
      if (closed) return;
      ws = new WebSocket(buildWsUrl('/api/clash/memory'));
      ws.onmessage = (evt) => {
        try {
          const data = JSON.parse(evt.data) as { inuse?: number };
          if (typeof data.inuse === 'number') {
            setMemoryBytes(data.inuse);
          }
        } catch {
          // ignore
        }
      };
      ws.onclose = () => {
        if (!closed) {
          retryTimer = window.setTimeout(connect, 3000);
        }
      };
    };

    connect();
    return () => {
      closed = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      ws?.close();
    };
  }, [enabled, coreStatus?.running]);

  // Lightweight connections counter WS
  useEffect(() => {
    if (!enabled || !coreStatus?.running) return;
    let closed = false;
    let ws: WebSocket | null = null;
    let retryTimer: number | undefined;

    const connect = () => {
      if (closed) return;
      ws = new WebSocket(buildWsUrl('/api/clash/connections'));
      ws.onmessage = (evt) => {
        try {
          const snap = JSON.parse(evt.data) as {
            connections?: unknown[];
            uploadTotal?: number;
            downloadTotal?: number;
          };
          setConnectionCount(snap.connections?.length ?? 0);
          if (typeof snap.uploadTotal === 'number') setUploadTotal(snap.uploadTotal);
          if (typeof snap.downloadTotal === 'number') setDownloadTotal(snap.downloadTotal);
        } catch {
          // ignore
        }
      };
      ws.onclose = () => {
        if (!closed) {
          retryTimer = window.setTimeout(connect, 3500);
        }
      };
    };

    connect();
    return () => {
      closed = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      ws?.close();
    };
  }, [enabled, coreStatus?.running]);

  return (
    <LiveContext.Provider
      value={{
        coreStatus,
        clashConfigs,
        traffic,
        currentUp,
        currentDown,
        memoryBytes,
        connectionCount,
        rulesCount,
        uploadTotal,
        downloadTotal,
        refreshCore,
      }}
    >
      {children}
    </LiveContext.Provider>
  );
}

export function useLive() {
  const ctx = useContext(LiveContext);
  if (!ctx) throw new Error('useLive must be used inside LiveProvider');
  return ctx;
}
