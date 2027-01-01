type Props = { size?: number; className?: string };

const base = (size: number) => ({
  width: size,
  height: size,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2.45,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
});

export const HomeIcon = ({ size = 24, className }: Props) => (
  <svg {...base(size)} strokeWidth={2.95} className={className} aria-hidden="true">
    <path d="M3.5 10.6 12 3.5l8.5 7.1V20a.8.8 0 0 1-.8.8H4.3a.8.8 0 0 1-.8-.8z" />
    <path d="M9.4 20.8v-5.6h5.2v5.6" />
    <path d="M3.5 10.6 12 3.5l8.5 7.1-.9 1.1L12 5.2 4.4 11.7z" fill="currentColor" stroke="none" />
  </svg>
);

export const ModsIcon = ({ size = 24, className }: Props) => (
  <svg width={size} height={size} viewBox="0 0 24 24" className={className} aria-hidden="true">
    <path
      d="M4 9.2a2 2 0 0 1 2-2h3.3a2.45 2.45 0 1 1 4.3 0H18a2 2 0 0 1 2 2v2.2a2.45 2.45 0 1 1 0 4.4v2.4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"
      fill="currentColor"
    />
  </svg>
);

export const ProfilesIcon = ({ size = 24, className }: Props) => (
  <svg width={size} height={size} viewBox="0 0 24 24" className={className} aria-hidden="true">
    <path
      d="M3.4 7.4a1.4 1.4 0 0 1 1.4-1.4h3.6l1.8 2.2h7.9a1.4 1.4 0 0 1 1.4 1.4v7.9a1.4 1.4 0 0 1-1.4 1.4H4.8a1.4 1.4 0 0 1-1.4-1.4z"
      fill="currentColor"
    />
  </svg>
);

export const SettingsIcon = ({ size = 24, className }: Props) => (
  <svg {...base(size)} className={className} aria-hidden="true">
    <circle cx="12" cy="12" r="3.1" />
    <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2v.2a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.6 1.7 1.7 0 0 0-1.9.4l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0-1.2-2.9H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.6-1.1 1.7 1.7 0 0 0-.4-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" />
  </svg>
);

export const ChevronIcon = ({ size = 14, className }: Props) => (
  <svg {...base(size)} className={className} strokeWidth={2} aria-hidden="true">
    <path d="m5 8.5 5 5 5-5" />
  </svg>
);

export const PlayIcon = ({ width = 27, height = 29, className }: { width?: number; height?: number; className?: string }) => (
  <svg width={width} height={height} viewBox="0 0 27 29" className={className} aria-hidden="true">
    <path d="M0.6 0.9c0-.6.6-1 1.2-.7l24.4 13c.6.3.6 1.2 0 1.5L1.8 27.8c-.6.3-1.2-.1-1.2-.7z" fill="currentColor" />
  </svg>
);
