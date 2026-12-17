export function BrandLogo({ className = 'w-9 h-9' }: { className?: string }) {
  return (
    <svg viewBox="0 0 64 64" fill="none" className={className} aria-hidden="true">
      <defs>
        <linearGradient id="concord-grad" x1="6" y1="6" x2="58" y2="58" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#5B73F1" />
          <stop offset="100%" stopColor="#38BDF8" />
        </linearGradient>
      </defs>
      <rect width="64" height="64" rx="18" fill="url(#concord-grad)" />
      <path
        d="M32 13L49 23V41L32 51L15 41V23L32 13Z"
        stroke="white"
        strokeWidth="3.5"
        strokeLinejoin="round"
      />
      <path
        d="M32 13V32M32 32L49 23M32 32L15 23M32 32V51"
        stroke="white"
        strokeOpacity="0.82"
        strokeWidth="2.6"
        strokeLinecap="round"
      />
      <circle cx="32" cy="32" r="4" fill="white" />
    </svg>
  );
}
