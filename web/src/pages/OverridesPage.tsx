import { useCallback, useEffect, useState } from 'react';
import { AlertTriangle, Code2, Network, Router, Save } from 'lucide-react';
import { api, ApiError } from '../lib/api';
import type { CheckResult, Overrides } from '../types/api';
import { useI18n } from '../context/I18nContext';
import { useToast } from '../context/ToastContext';
import { useLive } from '../context/LiveContext';
import { Badge, Button, Card, Input, Modal, SegmentedControl, Switch, Textarea } from '../components/ui';
import { CheckReportModal } from '../components/CheckReportModal';

type TabKey = 'network' | 'dns' | 'tun' | 'sniffer' | 'rules';

const linesToArr = (v: string) =>
  v
    .split('\n')
    .map((s) => s.trim())
    .filter(Boolean);

const arrToLines = (arr?: string[]) => (arr ?? []).join('\n');

export function OverridesPage() {
  const { t } = useI18n();
  const toast = useToast();
  const { coreStatus, refreshCore } = useLive();
  const tunUnavailable = coreStatus !== null && coreStatus.tunCapable === false;

  const [tab, setTab] = useState<TabKey>('network');
  const [ov, setOv] = useState<Overrides | null>(null);
  const [saving, setSaving] = useState(false);
  const [previewYaml, setPreviewYaml] = useState<string | null>(null);
  const [checkResult, setCheckResult] = useState<CheckResult | null>(null);
  const [checkOpen, setCheckOpen] = useState(false);

  const load = useCallback(async () => {
    try {
      const data = await api.getOverrides();
      setOv(data);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Failed to load overrides');
    }
  }, [toast]);

  useEffect(() => {
    load();
  }, [load]);

  const handleSave = async () => {
    if (!ov) return;
    setSaving(true);
    try {
      const res = await api.saveOverrides(ov);
      setOv(res.overrides);
      await refreshCore();
      toast.success(t.overrides.saved);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Save failed');
    } finally {
      setSaving(false);
    }
  };

  const handlePreset = async (preset: 'lan-proxy' | 'gateway') => {
    setSaving(true);
    try {
      const res = await api.applyPreset(preset);
      setOv(res.overrides);
      await refreshCore();
      toast.success(t.overrides.presetApplied);
    } catch (err) {
      if (err instanceof ApiError && err.data?.check) {
        setCheckResult(err.data.check as CheckResult);
        setCheckOpen(true);
      }
      toast.error(err instanceof Error ? err.message : 'Preset failed');
    } finally {
      setSaving(false);
    }
  };

  const handlePreview = async () => {
    try {
      const res = await api.effectiveConfig();
      setPreviewYaml(res.yaml);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : 'Preview failed');
    }
  };

  if (!ov) return null;

  return (
    <div className="space-y-5">
      {/* Header & Presets */}
      <Card className="space-y-4">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="max-w-2xl">
            <h2 className="text-base font-bold">{t.overrides.title}</h2>
            <p className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed">
              {t.overrides.subtitle}
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Button variant="secondary" size="sm" onClick={handlePreview}>
              <Code2 className="w-4 h-4" />
              {t.overrides.previewYaml}
            </Button>
            <Button variant="primary" size="sm" disabled={saving} onClick={handleSave}>
              <Save className="w-4 h-4" />
              {t.overrides.saveApply}
            </Button>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
          <button
            type="button"
            disabled={saving}
            onClick={() => handlePreset('lan-proxy')}
            className="fl-tonal p-4 text-left hover:border-[var(--accent)] transition-colors flex items-center gap-3.5"
          >
            <div className="w-10 h-10 rounded-2xl bg-[var(--bg-surface)] text-[var(--accent-text)] flex items-center justify-center shrink-0">
              <Network className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <div className="text-sm font-semibold">{t.dashboard.lanProxyTitle}</div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5">
                {t.dashboard.lanProxyDesc}
              </div>
            </div>
          </button>

          <button
            type="button"
            disabled={saving || tunUnavailable}
            title={tunUnavailable ? coreStatus?.tunIncapableReason || t.dashboard.gatewayUnavailableHint : undefined}
            onClick={() => handlePreset('gateway')}
            className={`fl-tonal p-4 text-left transition-colors flex flex-col gap-2.5 ${
              tunUnavailable ? 'opacity-75 cursor-not-allowed' : 'hover:border-emerald-500'
            }`}
          >
            <div className="flex items-center gap-3.5">
              <div className="w-10 h-10 rounded-2xl bg-[var(--bg-surface)] text-emerald-600 dark:text-emerald-400 flex items-center justify-center shrink-0">
                <Router className="w-5 h-5" />
              </div>
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="text-sm font-semibold">{t.dashboard.gatewayTitle}</span>
                  {tunUnavailable && (
                    <Badge tone="warn">{t.dashboard.gatewayRequiresContainer}</Badge>
                  )}
                </div>
                <div className="text-xs text-[var(--text-muted)] mt-0.5">
                  {t.dashboard.gatewayDesc}
                </div>
              </div>
            </div>
            {tunUnavailable && (
              <div className="text-xs text-amber-700 dark:text-amber-300 bg-amber-500/10 border border-amber-500/20 rounded-xl px-3 py-2 flex items-start gap-2 leading-relaxed">
                <AlertTriangle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>
                  {t.dashboard.gatewayUnavailableHint}
                  {coreStatus?.tunIncapableReason ? ` (${coreStatus.tunIncapableReason})` : ''}
                </span>
              </div>
            )}
          </button>
        </div>
      </Card>

      {/* Tabs */}
      <div className="overflow-x-auto pb-1">
        <SegmentedControl
          value={tab}
          onChange={setTab}
          options={[
            { value: 'network', label: t.overrides.tabNetwork },
            { value: 'dns', label: t.overrides.tabDns },
            { value: 'tun', label: t.overrides.tabTun },
            { value: 'sniffer', label: t.overrides.tabSniffer },
            { value: 'rules', label: t.overrides.tabRules },
          ]}
        />
      </div>

      {/* Tab Content */}
      {tab === 'network' && (
        <Card className="space-y-5">
          <div className="flex items-center justify-between pb-4 border-b border-[var(--border-subtle)]">
            <span className="font-semibold text-sm">{t.overrides.enableSection}</span>
            <Switch
              checked={ov.network.enable}
              onChange={(enable) => setOv({ ...ov, network: { ...ov.network, enable } })}
            />
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">mixed-port</label>
              <Input
                type="number"
                value={ov.network.mixedPort ?? 7890}
                onChange={(e) =>
                  setOv({ ...ov, network: { ...ov.network, mixedPort: Number(e.target.value) } })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">bind-address</label>
              <Input
                value={ov.network.bindAddress ?? '*'}
                onChange={(e) =>
                  setOv({ ...ov, network: { ...ov.network, bindAddress: e.target.value } })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">mode</label>
              <select
                value={ov.network.mode ?? 'rule'}
                onChange={(e) => setOv({ ...ov, network: { ...ov.network, mode: e.target.value } })}
                className="w-full px-3.5 py-2 rounded-xl text-sm bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
              >
                <option value="rule">rule</option>
                <option value="global">global</option>
                <option value="direct">direct</option>
              </select>
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">log-level</label>
              <select
                value={ov.network.logLevel ?? 'info'}
                onChange={(e) =>
                  setOv({ ...ov, network: { ...ov.network, logLevel: e.target.value } })
                }
                className="w-full px-3.5 py-2 rounded-xl text-sm bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
              >
                <option value="silent">silent</option>
                <option value="error">error</option>
                <option value="warning">warning</option>
                <option value="info">info</option>
                <option value="debug">debug</option>
              </select>
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">allow-lan</span>
              <Switch
                checked={ov.network.allowLan ?? true}
                onChange={(allowLan) => setOv({ ...ov, network: { ...ov.network, allowLan } })}
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">ipv6</span>
              <Switch
                checked={ov.network.ipv6 ?? false}
                onChange={(ipv6) => setOv({ ...ov, network: { ...ov.network, ipv6 } })}
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">unified-delay</span>
              <Switch
                checked={ov.network.unifiedDelay ?? true}
                onChange={(unifiedDelay) =>
                  setOv({ ...ov, network: { ...ov.network, unifiedDelay } })
                }
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">tcp-concurrent</span>
              <Switch
                checked={ov.network.tcpConcurrent ?? true}
                onChange={(tcpConcurrent) =>
                  setOv({ ...ov, network: { ...ov.network, tcpConcurrent } })
                }
              />
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="text-xs font-medium text-[var(--text-secondary)]">
              authentication (user:pass, {t.overrides.onePerLine})
            </label>
            <Textarea
              rows={3}
              className="font-mono text-xs"
              placeholder="admin:strongpassword"
              value={arrToLines(ov.network.authentication)}
              onChange={(e) =>
                setOv({
                  ...ov,
                  network: { ...ov.network, authentication: linesToArr(e.target.value) },
                })
              }
            />
          </div>
        </Card>
      )}

      {tab === 'dns' && (
        <Card className="space-y-5">
          <div className="flex items-center justify-between pb-4 border-b border-[var(--border-subtle)]">
            <span className="font-semibold text-sm">{t.overrides.enableSection}</span>
            <Switch
              checked={ov.dns.enable}
              onChange={(enable) => setOv({ ...ov, dns: { ...ov.dns, enable } })}
            />
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">listen</label>
              <Input
                value={ov.dns.listen ?? '0.0.0.0:1053'}
                onChange={(e) => setOv({ ...ov, dns: { ...ov.dns, listen: e.target.value } })}
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">enhanced-mode</label>
              <select
                value={ov.dns.enhancedMode ?? 'fake-ip'}
                onChange={(e) => setOv({ ...ov, dns: { ...ov.dns, enhancedMode: e.target.value } })}
                className="w-full px-3.5 py-2 rounded-xl text-sm bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
              >
                <option value="fake-ip">fake-ip</option>
                <option value="redir-host">redir-host</option>
              </select>
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">fake-ip-range</label>
              <Input
                value={ov.dns.fakeIpRange ?? '198.18.0.1/16'}
                onChange={(e) => setOv({ ...ov, dns: { ...ov.dns, fakeIpRange: e.target.value } })}
              />
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                default-nameserver ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.dns.defaultNameserver)}
                onChange={(e) =>
                  setOv({
                    ...ov,
                    dns: { ...ov.dns, defaultNameserver: linesToArr(e.target.value) },
                  })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                nameserver ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.dns.nameserver)}
                onChange={(e) =>
                  setOv({ ...ov, dns: { ...ov.dns, nameserver: linesToArr(e.target.value) } })
                }
              />
            </div>
            <div className="space-y-1.5 md:col-span-2">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                fake-ip-filter ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.dns.fakeIpFilter)}
                onChange={(e) =>
                  setOv({ ...ov, dns: { ...ov.dns, fakeIpFilter: linesToArr(e.target.value) } })
                }
              />
            </div>
          </div>
        </Card>
      )}

      {tab === 'tun' && (
        <Card className="space-y-5">
          {tunUnavailable && (
            <div className="text-xs text-amber-700 dark:text-amber-300 bg-amber-500/10 border border-amber-500/20 rounded-xl px-4 py-3 flex items-start gap-2.5 leading-relaxed">
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <div className="space-y-1">
                <div className="font-semibold">{t.overrides.tunIncapableTitle}</div>
                <div>{t.overrides.tunIncapableDesc}</div>
                {coreStatus?.tunIncapableReason && (
                  <div className="font-mono opacity-90">{coreStatus.tunIncapableReason}</div>
                )}
              </div>
            </div>
          )}

          <div className="flex items-center justify-between pb-4 border-b border-[var(--border-subtle)]">
            <span className="font-semibold text-sm">{t.overrides.enableSection}</span>
            <Switch
              checked={ov.tun.enable}
              onChange={(enable) =>
                setOv({
                  ...ov,
                  tun: {
                    ...ov.tun,
                    enable,
                    forceDisable: enable ? false : ov.tun.forceDisable,
                  },
                })
              }
            />
          </div>

          <div className="fl-tonal px-4 py-3 flex items-center justify-between gap-4">
            <div className="min-w-0">
              <div className="text-sm font-medium">{t.overrides.tunForceDisable}</div>
              <div className="text-xs text-[var(--text-muted)] mt-0.5 leading-relaxed">
                {t.overrides.tunForceDisableDesc}
              </div>
            </div>
            <Switch
              checked={ov.tun.forceDisable ?? false}
              onChange={(forceDisable) =>
                setOv({
                  ...ov,
                  tun: {
                    ...ov.tun,
                    forceDisable,
                    enable: forceDisable ? false : ov.tun.enable,
                  },
                })
              }
            />
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">device</label>
              <Input
                value={ov.tun.device ?? 'concord0'}
                onChange={(e) => setOv({ ...ov, tun: { ...ov.tun, device: e.target.value } })}
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">mtu</label>
              <Input
                type="number"
                value={ov.tun.mtu ?? 9000}
                onChange={(e) => setOv({ ...ov, tun: { ...ov.tun, mtu: Number(e.target.value) } })}
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                congestion-controller
              </label>
              <select
                value={ov.tun.congestionController ?? 'cubic'}
                onChange={(e) =>
                  setOv({ ...ov, tun: { ...ov.tun, congestionController: e.target.value } })
                }
                className="w-full px-3.5 py-2 rounded-xl text-sm bg-[var(--bg-tonal)] border border-[var(--border-subtle)]"
              >
                <option value="cubic">cubic</option>
                <option value="bbr">bbr</option>
                <option value="reno">reno</option>
              </select>
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">auto-route</span>
              <Switch
                checked={ov.tun.autoRoute ?? true}
                onChange={(autoRoute) => setOv({ ...ov, tun: { ...ov.tun, autoRoute } })}
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">auto-detect-interface</span>
              <Switch
                checked={ov.tun.autoDetectInterface ?? true}
                onChange={(autoDetectInterface) =>
                  setOv({ ...ov, tun: { ...ov.tun, autoDetectInterface } })
                }
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">strict-route</span>
              <Switch
                checked={ov.tun.strictRoute ?? false}
                onChange={(strictRoute) => setOv({ ...ov, tun: { ...ov.tun, strictRoute } })}
              />
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                dns-hijack ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.tun.dnsHijack)}
                onChange={(e) =>
                  setOv({ ...ov, tun: { ...ov.tun, dnsHijack: linesToArr(e.target.value) } })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                route-exclude-address ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.tun.routeExcludeAddress)}
                onChange={(e) =>
                  setOv({
                    ...ov,
                    tun: { ...ov.tun, routeExcludeAddress: linesToArr(e.target.value) },
                  })
                }
              />
            </div>
          </div>
        </Card>
      )}

      {tab === 'sniffer' && (
        <Card className="space-y-5">
          <div className="flex items-center justify-between pb-4 border-b border-[var(--border-subtle)]">
            <span className="font-semibold text-sm">{t.overrides.enableSection}</span>
            <Switch
              checked={ov.sniffer.enable}
              onChange={(enable) => setOv({ ...ov, sniffer: { ...ov.sniffer, enable } })}
            />
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">parse-pure-ip</span>
              <Switch
                checked={ov.sniffer.parsePureIp ?? true}
                onChange={(parsePureIp) =>
                  setOv({ ...ov, sniffer: { ...ov.sniffer, parsePureIp } })
                }
              />
            </div>
            <div className="fl-tonal px-4 py-3 flex items-center justify-between">
              <span className="text-sm">override-destination</span>
              <Switch
                checked={ov.sniffer.overrideDestination ?? false}
                onChange={(overrideDestination) =>
                  setOv({ ...ov, sniffer: { ...ov.sniffer, overrideDestination } })
                }
              />
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                force-domain ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.sniffer.forceDomain)}
                onChange={(e) =>
                  setOv({
                    ...ov,
                    sniffer: { ...ov.sniffer, forceDomain: linesToArr(e.target.value) },
                  })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                skip-domain ({t.overrides.onePerLine})
              </label>
              <Textarea
                rows={4}
                className="font-mono text-xs"
                value={arrToLines(ov.sniffer.skipDomain)}
                onChange={(e) =>
                  setOv({
                    ...ov,
                    sniffer: { ...ov.sniffer, skipDomain: linesToArr(e.target.value) },
                  })
                }
              />
            </div>
          </div>
        </Card>
      )}

      {tab === 'rules' && (
        <Card className="space-y-5">
          <div className="flex items-center justify-between pb-4 border-b border-[var(--border-subtle)]">
            <span className="font-semibold text-sm">{t.overrides.enableSection}</span>
            <Switch
              checked={ov.rules.enable}
              onChange={(enable) => setOv({ ...ov, rules: { ...ov.rules, enable } })}
            />
          </div>

          <div className="space-y-4">
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.overrides.prependRules}
              </label>
              <Textarea
                rows={6}
                className="font-mono text-xs"
                placeholder="DOMAIN-SUFFIX,my-lan.local,DIRECT&#10;DOMAIN-KEYWORD,openai,Proxy"
                value={arrToLines(ov.rules.prependRules)}
                onChange={(e) =>
                  setOv({ ...ov, rules: { ...ov.rules, prependRules: linesToArr(e.target.value) } })
                }
              />
            </div>
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[var(--text-secondary)]">
                {t.overrides.appendRules}
              </label>
              <Textarea
                rows={6}
                className="font-mono text-xs"
                placeholder="GEOIP,CN,DIRECT"
                value={arrToLines(ov.rules.appendRules)}
                onChange={(e) =>
                  setOv({ ...ov, rules: { ...ov.rules, appendRules: linesToArr(e.target.value) } })
                }
              />
            </div>
          </div>
        </Card>
      )}

      {/* Preview Effective YAML Modal */}
      <Modal
        open={previewYaml !== null}
        onClose={() => setPreviewYaml(null)}
        title={t.overrides.previewYaml}
        width="max-w-4xl"
        footer={<Button onClick={() => setPreviewYaml(null)}>{t.profiles.cancel}</Button>}
      >
        <pre className="text-xs font-mono bg-[var(--bg-tonal)] p-4 rounded-2xl overflow-x-auto leading-relaxed">
          {previewYaml}
        </pre>
      </Modal>

      <CheckReportModal
        open={checkOpen}
        onClose={() => setCheckOpen(false)}
        result={checkResult}
      />
    </div>
  );
}
