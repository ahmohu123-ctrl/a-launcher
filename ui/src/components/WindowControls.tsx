import { L } from "../design/layout";
import type { WindowAction } from "../ipc/api";

function Control({ x, label, onClick, children }: { x: number; label: string; onClick: () => void; children: React.ReactNode }) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={label}
      className="absolute grid place-items-center rounded-md text-[#b9bcc6] transition-colors duration-150 hover:bg-white/10 hover:text-white"
      style={{ left: x - L.controls.hit / 2, top: L.controls.y - L.controls.hit / 2, width: L.controls.hit, height: L.controls.hit }}
    >
      {children}
    </button>
  );
}

export function WindowControls({ onAction }: { onAction: (a: WindowAction) => void }) {
  return (
    <div className="absolute inset-0">
      <Control x={L.controls.minimizeX} label="Minimize" onClick={() => onAction("minimize")}>
        <svg width="16" height="2" viewBox="0 0 16 2" aria-hidden="true"><rect width="16" height="1.5" y="0.25" fill="currentColor" /></svg>
      </Control>
      <Control x={L.controls.maximizeX} label="Maximize" onClick={() => onAction("maximize")}>
        <svg width="15" height="15" viewBox="0 0 15 15" fill="none" aria-hidden="true"><rect x="0.9" y="0.9" width="13.2" height="13.2" rx="1.8" stroke="currentColor" strokeWidth="1.5" /></svg>
      </Control>
      <Control x={L.controls.closeX} label="Close" onClick={() => onAction("close")}>
        <svg width="15" height="15" viewBox="0 0 15 15" fill="none" aria-hidden="true"><path d="M1.4 1.4l12.2 12.2M13.6 1.4L1.4 13.6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" /></svg>
      </Control>
    </div>
  );
}
