import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { L } from "../design/layout";
import { ChevronIcon, PlayIcon } from "./icons";
import type { Instance } from "../ipc/api";

export function PlayBar({
  instance,
  profiles,
  onPlay,
  onPickProfile,
  onCreateProfile,
  busy,
}: {
  instance: Instance | null;
  profiles: Instance[];
  onPlay: () => void;
  onPickProfile: (id: string) => void;
  onCreateProfile: () => void;
  busy: boolean;
}) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open]);

  return (
    <div ref={box}>
      <motion.button
        type="button"
        onClick={onPlay}
        disabled={busy}
        title={instance ? `Play ${instance.name}` : "Create a profile first"}
        whileTap={{ scale: 0.99 }}
        transition={{ duration: 0.12 }}
        className="absolute flex items-center border border-[color:var(--border)] transition-colors duration-150 hover:border-white/25 disabled:opacity-60"
        style={{
          left: L.play.left,
          top: L.play.top,
          width: L.play.width,
          height: L.play.height,
          borderRadius: L.play.radius,
          background: "var(--surface)",
        }}
      >
        <span className="absolute grid place-items-center text-[color:var(--accent)]" style={{ left: L.playIcon.cx - L.play.left - L.playIcon.width / 2, width: L.playIcon.width }}>
          <PlayIcon width={L.playIcon.width} height={L.playIcon.height} />
        </span>
        <span className="font-medium text-[color:var(--text)]" style={{ marginLeft: L.playText.left - L.play.left, fontSize: L.playText.size }}>
          Play
        </span>
      </motion.button>

      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label="Select active profile"
        className="absolute flex items-center border border-[color:var(--border)] transition-colors duration-150 hover:border-white/25"
        style={{
          left: L.chip.left,
          top: L.chip.top,
          width: L.chip.width,
          height: L.chip.height,
          borderRadius: L.chip.radius,
          background: "var(--surface)",
        }}
      >
        <span className="absolute flex flex-col" style={{ left: L.versionText.left - L.chip.left, top: 22 }}>
          <span className="text-[10px] uppercase tracking-[0.14em] text-[color:var(--text-dim)]">
            {instance ? instance.name : "No profile"}
          </span>
          <span className="text-[color:var(--text)]" style={{ fontSize: L.versionText.size, lineHeight: "22px" }}>
            {instance ? instance.gameVersion : "—"}
          </span>
        </span>
        <span className="absolute text-[#c6c9d2]" style={{ left: L.chipChevron.cx - L.chip.left - 7, top: L.chip.height / 2 - 7 }}>
          <ChevronIcon size={14} />
        </span>
      </button>

      <AnimatePresence>
        {open && (
          <motion.ul
            role="listbox"
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 6 }}
            transition={{ duration: 0.16, ease: [0.2, 0.8, 0.2, 1] }}
            className="absolute max-h-[248px] w-[196px] overflow-y-auto rounded-xl border border-[color:var(--border)] bg-[#0d0f14]/95 p-1.5 text-[13px] shadow-[0_18px_40px_rgba(0,0,0,0.5)]"
            style={{ left: L.chip.left + L.chip.width - 196, bottom: 810 - L.chip.top + 8 }}
          >
            {profiles.length === 0 && (
              <li>
                <button
                  type="button"
                  onClick={() => {
                    onCreateProfile();
                    setOpen(false);
                  }}
                  className="w-full rounded-lg px-2.5 py-1.5 text-left text-muted transition-colors hover:bg-white/8 hover:text-white"
                >
                  No profiles yet — create one
                </button>
              </li>
            )}
            {profiles.map((p) => (
              <li key={p.id}>
                <button
                  type="button"
                  role="option"
                  aria-selected={instance?.id === p.id}
                  onClick={() => {
                    onPickProfile(p.id);
                    setOpen(false);
                  }}
                  className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left transition-colors hover:bg-white/8 ${
                    instance?.id === p.id ? "text-white" : "text-muted"
                  }`}
                >
                  <span>{p.name}</span>
                  <span className="text-[11px] text-dim">
                    {p.gameVersion} · {p.loader}
                  </span>
                </button>
              </li>
            ))}
          </motion.ul>
        )}
      </AnimatePresence>
    </div>
  );
}
