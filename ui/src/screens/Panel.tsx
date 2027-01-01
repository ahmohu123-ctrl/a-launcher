import type { ReactNode } from "react";

/**
 * Quiet surface for the screens that are not the home screen. The reference only
 * defines home, so these stay in the same visual language without inventing a
 * dashboard: one translucent panel, real rows, no cards inside cards.
 */
export function Panel({ title, subtitle, children }: { title: string; subtitle?: string; children: ReactNode }) {
  return (
    <section className="absolute left-[178px] top-[185px] w-[760px] rounded-2xl border border-[color:var(--border-soft)] bg-[color:var(--panel)] p-6">
      <h1 className="text-[18px] font-medium text-[color:var(--text)]">{title}</h1>
      {subtitle && <p className="mt-1 text-[13px] text-[color:var(--text-dim)]">{subtitle}</p>}
      <div className="mt-5">{children}</div>
    </section>
  );
}

export function Row({ label, value, action }: { label: string; value?: string; action?: ReactNode }) {
  return (
    <div className="flex items-center justify-between border-b border-white/6 py-2.5 last:border-0">
      <span className="text-[13px] text-[color:var(--text)]">{label}</span>
      <span className="flex items-center gap-3 text-[13px] text-[color:var(--text-muted)]">
        {value}
        {action}
      </span>
    </div>
  );
}
