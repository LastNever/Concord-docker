export interface AuthStatus {
  authEnabled: boolean;
  authenticated: boolean;
  fromEnv: boolean;
}

export interface CheckWarning {
  level: 'warning' | 'info' | string;
  code: string;
  path?: string;
  key?: string;
  message: string;
  subject?: Record<string, unknown>;
}

export interface CheckResult {
  valid: boolean;
  error?: string;
  warnings: CheckWarning[];
  raw?: string;
}

export interface CoreStatus {
  running: boolean;
  pid: number;
  startedAt?: string;
  uptimeSeconds: number;
  restartCount: number;
  concordVersion: string;
  controlVersion: string;
  coreAddr: string;
  activeProfileId: string;
  activeProfileName: string;
  memoryRssBytes: number;
  lastError?: string;
  lastCheck?: CheckResult;
  platform: string;
  tunCapable?: boolean;
  tunIncapableReason?: string;
}

export interface SubscriptionInfo {
  upload: number;
  download: number;
  total: number;
  expire: number;
}

export interface ProfileMeta {
  id: string;
  name: string;
  type: 'url' | 'file' | 'inline';
  url?: string;
  autoUpdate: boolean;
  updateIntervalHours: number;
  updatedAt: string;
  createdAt: string;
  subscription?: SubscriptionInfo;
  lastError?: string;
  size: number;
}

export interface ProfilesState {
  activeId: string;
  items: ProfileMeta[];
}

export interface NetworkOverride {
  enable: boolean;
  mode?: string;
  mixedPort?: number;
  port?: number;
  socksPort?: number;
  redirPort?: number;
  tproxyPort?: number;
  allowLan?: boolean;
  bindAddress?: string;
  ipv6?: boolean;
  logLevel?: string;
  unifiedDelay?: boolean;
  tcpConcurrent?: boolean;
  findProcessMode?: string;
  lanAllowedIps?: string[];
  lanDisallowedIps?: string[];
  authentication?: string[];
}

export interface DNSOverride {
  enable: boolean;
  listen?: string;
  ipv6?: boolean;
  enhancedMode?: string;
  fakeIpRange?: string;
  fakeIpFilter?: string[];
  defaultNameserver?: string[];
  nameserver?: string[];
  fallback?: string[];
  useHosts?: boolean;
  respectRules?: boolean;
  appendSystem?: boolean;
}

export interface TUNOverride {
  enable: boolean;
  forceDisable?: boolean;
  device?: string;
  autoRoute?: boolean;
  autoRedirect?: boolean;
  autoDetectInterface?: boolean;
  strictRoute?: boolean;
  mtu?: number;
  congestionController?: string;
  dnsHijack?: string[];
  routeExcludeAddress?: string[];
}

export interface SnifferOverride {
  enable: boolean;
  parsePureIp?: boolean;
  overrideDestination?: boolean;
  forceDomain?: string[];
  skipDomain?: string[];
  httpPorts?: string[];
  tlsPorts?: string[];
  quicPorts?: string[];
}

export interface RulesOverride {
  enable: boolean;
  prependRules?: string[];
  appendRules?: string[];
}

export interface Overrides {
  network: NetworkOverride;
  dns: DNSOverride;
  tun: TUNOverride;
  sniffer: SnifferOverride;
  rules: RulesOverride;
}

export interface MitmLimits {
  maxBodySize: number;
  bodyBuffer: number;
  certificateCache: number;
  maxSessions: number;
  scriptConcurrency: number;
  scriptMemory: number;
  captureEntries: number;
  captureBytes: number;
}

export interface MitmModule {
  id: string;
  name: string;
  format: 'surge' | 'loon' | 'qx' | 'stash' | 'auto' | string;
  enabled: boolean;
  url?: string;
  content: string;
  arguments?: Record<string, string>;
  updatedAt: string;
}

export interface MitmConfig {
  enable: boolean;
  hostname: string[];
  hostnameDisabled: string[];
  skipServerCertVerify: boolean;
  skipServerCertVerifyHostname: string[];
  clientSourceAddress: string[];
  h2: boolean;
  autoQuicBlock?: boolean;
  moduleLanguage?: string;
  modulePolicy?: Record<string, string>;
  limits: MitmLimits;
  modules: MitmModule[];
}

export interface MitmResponse {
  config: MitmConfig;
  caAvailable: boolean;
  caFilename: string;
  mitmDir: string;
}

// Clash REST/WS API shapes
export interface ClashConfigs {
  port: number;
  'socks-port': number;
  'redir-port': number;
  'tproxy-port': number;
  'mixed-port': number;
  'allow-lan': boolean;
  'bind-address': string;
  mode: 'rule' | 'global' | 'direct' | string;
  'log-level': string;
  ipv6: boolean;
  tun?: {
    enable: boolean;
    device?: string;
    'auto-route'?: boolean;
    'auto-detect-interface'?: boolean;
    mtu?: number;
  };
}

export interface ProxyHistoryItem {
  time: string;
  delay: number;
}

export interface ClashProxy {
  name: string;
  type: string;
  udp?: boolean;
  now?: string;
  all?: string[];
  fixed?: string;
  alive?: boolean;
  history?: ProxyHistoryItem[];
  /** Present on nodes delivered via proxy-providers (core field: provider-name). */
  provider?: string;
  'provider-name'?: string;
}

export interface ClashProvidersProxiesResponse {
  providers: Record<
    string,
    {
      name: string;
      type: string;
      vehicleType: string;
      proxies?: ClashProxy[];
      updatedAt?: string;
      subscriptionInfo?: {
        Upload?: number;
        Download?: number;
        Total?: number;
        Expire?: number;
      };
    }
  >;
}

export interface ClashProxiesResponse {
  proxies: Record<string, ClashProxy>;
}

export interface ClashRule {
  index?: number;
  type: string;
  payload: string;
  proxy: string;
  size?: number;
  extra?: {
    disabled?: boolean;
    hitCount?: number;
    hitAt?: string;
    missCount?: number;
    missAt?: string;
  };
}

export interface ClashRulesResponse {
  rules: ClashRule[];
}

export interface ClashConnectionMetadata {
  network: string;
  type: string;
  sourceIP: string;
  destinationIP: string;
  sourcePort: string;
  destinationPort: string;
  host: string;
  dnsMode?: string;
  processPath?: string;
  process?: string;
}

export interface ClashConnection {
  id: string;
  metadata: ClashConnectionMetadata;
  upload: number;
  download: number;
  start: string;
  chains: string[];
  rule: string;
  rulePayload: string;
}

export interface ClashConnectionsSnapshot {
  downloadTotal: number;
  uploadTotal: number;
  connections: ClashConnection[];
  memory?: number;
}

export interface TrafficPoint {
  up: number;
  down: number;
  ts: number;
}

export interface ClashLogEntry {
  id: number;
  type: string;
  payload: string;
  time: string;
}
