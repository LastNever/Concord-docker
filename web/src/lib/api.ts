import type {
  AuthStatus,
  CheckResult,
  ClashConfigs,
  ClashProvidersProxiesResponse,
  ClashProxiesResponse,
  ClashRulesResponse,
  CoreStatus,
  MitmConfig,
  MitmModule,
  MitmResponse,
  Overrides,
  ProfileMeta,
  ProfilesState,
} from '../types/api';

export class ApiError extends Error {
  status: number;
  data?: Record<string, unknown>;

  constructor(message: string, status: number, data?: Record<string, unknown>) {
    super(message);
    this.status = status;
    this.data = data;
  }
}

let unauthorizedHandler: (() => void) | null = null;

export function setUnauthorizedHandler(fn: () => void) {
  unauthorizedHandler = fn;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    credentials: 'same-origin',
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers ?? {}),
    },
    ...init,
  });

  if (res.status === 401 && !path.startsWith('/api/v1/auth/')) {
    unauthorizedHandler?.();
  }

  const text = await res.text();
  let parsed: unknown = undefined;
  if (text) {
    try {
      parsed = JSON.parse(text);
    } catch {
      parsed = text;
    }
  }

  if (!res.ok) {
    const obj = typeof parsed === 'object' && parsed !== null ? (parsed as Record<string, unknown>) : undefined;
    const msg =
      (obj?.error as string | undefined) ||
      (obj?.message as string | undefined) ||
      (typeof parsed === 'string' && parsed ? parsed : `HTTP ${res.status}`);
    throw new ApiError(msg, res.status, obj);
  }

  return parsed as T;
}

export function buildWsUrl(path: string): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${window.location.host}${path}`;
}

export const api = {
  // Auth
  authStatus: () => request<AuthStatus>('/api/v1/auth/status'),
  login: (secret: string) =>
    request<{ ok: boolean }>('/api/v1/auth/login', {
      method: 'POST',
      body: JSON.stringify({ secret }),
    }),
  logout: () => request<{ ok: boolean }>('/api/v1/auth/logout', { method: 'POST' }),
  changeSecret: (currentSecret: string, newSecret: string) =>
    request<{ ok: boolean; fromEnv: boolean }>('/api/v1/auth/change-secret', {
      method: 'POST',
      body: JSON.stringify({ currentSecret, newSecret }),
    }),

  // Core
  coreStatus: () => request<CoreStatus>('/api/v1/core/status'),
  coreLogs: () => request<{ lines: string[] }>('/api/v1/core/logs'),
  effectiveConfig: () => request<{ yaml: string }>('/api/v1/core/effective-config'),
  coreStart: () =>
    request<{ ok: boolean; check?: CheckResult; status: CoreStatus }>('/api/v1/core/start', {
      method: 'POST',
    }),
  coreStop: () =>
    request<{ ok: boolean; status: CoreStatus }>('/api/v1/core/stop', {
      method: 'POST',
    }),
  coreRestart: () =>
    request<{ ok: boolean; check?: CheckResult; status: CoreStatus }>('/api/v1/core/restart', {
      method: 'POST',
    }),
  coreReload: () =>
    request<{ ok: boolean; check?: CheckResult; status: CoreStatus }>('/api/v1/core/reload', {
      method: 'POST',
    }),

  // Profiles
  listProfiles: () => request<ProfilesState>('/api/v1/profiles'),
  getProfile: (id: string) => request<{ meta: ProfileMeta; content: string }>(`/api/v1/profiles/${id}`),
  createProfile: (payload: {
    name?: string;
    type: 'url' | 'file' | 'inline';
    url?: string;
    content?: string;
    autoUpdate?: boolean;
    updateIntervalHours?: number;
    activate?: boolean;
  }) =>
    request<{ profile: ProfileMeta; activated: boolean; reloadError?: string; check?: CheckResult }>(
      '/api/v1/profiles',
      { method: 'POST', body: JSON.stringify(payload) },
    ),
  updateProfile: (
    id: string,
    payload: {
      name?: string;
      url?: string;
      content?: string;
      autoUpdate?: boolean;
      updateIntervalHours?: number;
      apply?: boolean;
    },
  ) =>
    request<{ profile: ProfileMeta; check?: CheckResult }>(`/api/v1/profiles/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteProfile: (id: string) =>
    request<{ ok: boolean; profiles: ProfilesState; check?: CheckResult }>(`/api/v1/profiles/${id}`, {
      method: 'DELETE',
    }),
  activateProfile: (id: string) =>
    request<{ ok: boolean; activeId: string; check?: CheckResult }>(`/api/v1/profiles/${id}/activate`, {
      method: 'POST',
    }),
  refreshProfile: (id: string) =>
    request<{ profile: ProfileMeta; reloadError?: string; check?: CheckResult }>(
      `/api/v1/profiles/${id}/refresh`,
      { method: 'POST' },
    ),
  checkProfile: (id: string) =>
    request<CheckResult>(`/api/v1/profiles/${id}/check`, { method: 'POST' }),
  checkYaml: (content: string, withOverrides = true) =>
    request<CheckResult>('/api/v1/profiles/check-yaml', {
      method: 'POST',
      body: JSON.stringify({ content, withOverrides }),
    }),

  // Overrides
  getOverrides: () => request<Overrides>('/api/v1/overrides'),
  saveOverrides: (ov: Overrides) =>
    request<{ ok: boolean; overrides: Overrides; check?: CheckResult }>('/api/v1/overrides', {
      method: 'PUT',
      body: JSON.stringify(ov),
    }),
  applyPreset: (name: 'lan-proxy' | 'gateway') =>
    request<{ ok: boolean; preset: string; overrides: Overrides; check?: CheckResult }>(
      `/api/v1/overrides/preset/${name}`,
      { method: 'POST' },
    ),

  // MITM
  getMitm: () => request<MitmResponse>('/api/v1/mitm'),
  saveMitm: (cfg: MitmConfig) =>
    request<{ ok: boolean; config: MitmConfig; check?: CheckResult }>('/api/v1/mitm', {
      method: 'PUT',
      body: JSON.stringify(cfg),
    }),
  addMitmModule: (payload: {
    name?: string;
    format?: string;
    enabled: boolean;
    url?: string;
    content?: string;
  }) =>
    request<{ module: MitmModule; config: MitmConfig; check?: CheckResult }>('/api/v1/mitm/modules', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateMitmModule: (
    id: string,
    payload: Partial<Pick<MitmModule, 'name' | 'format' | 'enabled' | 'url' | 'content'>>,
  ) =>
    request<{ module: MitmModule; config: MitmConfig; check?: CheckResult }>(`/api/v1/mitm/modules/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteMitmModule: (id: string) =>
    request<{ ok: boolean; config: MitmConfig; check?: CheckResult }>(`/api/v1/mitm/modules/${id}`, {
      method: 'DELETE',
    }),
  refreshMitmModule: (id: string) =>
    request<{ module: MitmModule; config: MitmConfig; check?: CheckResult }>(
      `/api/v1/mitm/modules/${id}/refresh`,
      { method: 'POST' },
    ),

  // Backup
  importBackup: (bundle: unknown) =>
    request<{ ok: boolean; reloadError?: string; check?: CheckResult }>('/api/v1/backup/import', {
      method: 'POST',
      body: JSON.stringify(bundle),
    }),

  // Clash Proxy API
  clashConfigs: () => request<ClashConfigs>('/api/clash/configs'),
  clashPatchConfigs: (patch: Partial<ClashConfigs>) =>
    request<void>('/api/clash/configs', {
      method: 'PATCH',
      body: JSON.stringify(patch),
    }),
  clashProxies: () => request<ClashProxiesResponse>('/api/clash/proxies'),
  clashProvidersProxies: () =>
    request<ClashProvidersProxiesResponse>('/api/clash/providers/proxies'),
  clashUpdateProvider: (name: string) =>
    request<void>(`/api/clash/providers/proxies/${encodeURIComponent(name)}`, { method: 'PUT' }),
  clashSelectProxy: (group: string, name: string) =>
    request<void>(`/api/clash/proxies/${encodeURIComponent(group)}`, {
      method: 'PUT',
      body: JSON.stringify({ name }),
    }),
  clashProxyDelay: (name: string, url = 'https://www.gstatic.com/generate_204', timeout = 5000) =>
    request<{ delay: number }>(
      `/api/clash/proxies/${encodeURIComponent(name)}/delay?url=${encodeURIComponent(url)}&timeout=${timeout}`,
    ),
  clashGroupDelay: (group: string, url = 'https://www.gstatic.com/generate_204', timeout = 5000) =>
    request<Record<string, number>>(
      `/api/clash/group/${encodeURIComponent(group)}/delay?url=${encodeURIComponent(url)}&timeout=${timeout}`,
    ),
  clashRules: () => request<ClashRulesResponse>('/api/clash/rules'),
  clashDisableRules: (map: Record<string, boolean>) =>
    request<void>('/api/clash/rules/disable', {
      method: 'PATCH',
      body: JSON.stringify(map),
    }),
  clashCloseConnection: (id: string) =>
    request<void>(`/api/clash/connections/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  clashCloseAllConnections: () =>
    request<void>('/api/clash/connections', { method: 'DELETE' }),
};
