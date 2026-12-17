import type { TrafficPoint } from '../types/api';
import { formatSpeed } from '../lib/format';

export function TrafficChart({ data }: { data: TrafficPoint[] }) {
  const width = 640;
  const height = 160;
  const padY = 14;
  const maxVal = Math.max(1024, ...data.map((d) => Math.max(d.up, d.down))) * 1.15;

  const toPoints = (getter: (p: TrafficPoint) => number) => {
    if (data.length < 2) return '';
    return data
      .map((p, idx) => {
        const x = (idx / (data.length - 1)) * width;
        const y = height - padY - (getter(p) / maxVal) * (height - padY * 2);
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  };

  const toArea = (getter: (p: TrafficPoint) => number) => {
    const pts = toPoints(getter);
    if (!pts) return '';
    return `0,${height} ${pts} ${width},${height}`;
  };

  const downPoints = toPoints((d) => d.down);
  const upPoints = toPoints((d) => d.up);

  return (
    <div className="relative w-full">
      <div className="flex items-center justify-between text-[11px] font-mono tabular-nums text-[var(--text-muted)] mb-1">
        <span>Peak {formatSpeed(maxVal)}</span>
        <span>45s window</span>
      </div>
      <svg
        viewBox={`0 0 ${width} ${height}`}
        className="w-full h-40 overflow-visible"
        preserveAspectRatio="none"
        role="img"
        aria-label="Live network traffic chart"
      >
        <defs>
          <linearGradient id="downGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="#4F6BED" stopOpacity="0.35" />
            <stop offset="100%" stopColor="#4F6BED" stopOpacity="0.01" />
          </linearGradient>
          <linearGradient id="upGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="#10B981" stopOpacity="0.28" />
            <stop offset="100%" stopColor="#10B981" stopOpacity="0.01" />
          </linearGradient>
        </defs>
        {[0.25, 0.5, 0.75].map((ratio) => (
          <line
            key={ratio}
            x1="0"
            x2={width}
            y1={height * ratio}
            y2={height * ratio}
            stroke="currentColor"
            className="text-slate-400/15"
            strokeDasharray="4 4"
          />
        ))}
        {downPoints && <polygon points={toArea((d) => d.down)} fill="url(#downGrad)" />}
        {upPoints && <polygon points={toArea((d) => d.up)} fill="url(#upGrad)" />}
        {downPoints && (
          <polyline
            fill="none"
            stroke="#4F6BED"
            strokeWidth="2.5"
            strokeLinejoin="round"
            strokeLinecap="round"
            points={downPoints}
          />
        )}
        {upPoints && (
          <polyline
            fill="none"
            stroke="#10B981"
            strokeWidth="2"
            strokeLinejoin="round"
            strokeLinecap="round"
            points={upPoints}
          />
        )}
      </svg>
    </div>
  );
}
