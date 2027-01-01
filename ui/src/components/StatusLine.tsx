import { L } from "../design/layout";

export function StatusLine({ text, ready }: { text: string; ready: boolean }) {
  return (
    <div className="absolute flex items-center" style={{ left: L.status.dotCx - L.status.dotSize / 2, top: L.status.dotCy - L.status.dotSize / 2, height: L.status.dotSize }}>
      <span
        className="rounded-full"
        style={{
          width: L.status.dotSize,
          height: L.status.dotSize,
          background: ready ? "var(--accent)" : "#8a8f98",
        }}
      />
      <span className="text-[color:var(--text-muted)]" style={{ marginLeft: L.status.textLeft - (L.status.dotCx + L.status.dotSize / 2), fontSize: L.status.size, transform: "translateY(-2px)" }}>
        {text}
      </span>
    </div>
  );
}

export function Tagline() {
  return (
    <p
      className="absolute select-none text-right tracking-[0.02em] text-[#8b8e99]"
      style={{ right: 36, top: L.tagline.y + 1, fontSize: L.tagline.size }}
    >
      Step into another world…
    </p>
  );
}
