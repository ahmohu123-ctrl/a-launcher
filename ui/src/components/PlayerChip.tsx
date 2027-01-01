import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { L } from "../design/layout";
import { ChevronIcon } from "./icons";
import { SteveHead } from "./SteveHead";
import type { Account } from "../ipc/api";

export function PlayerChip({
  account,
  onAddAccount,
}: {
  account: Account | null;
  onAddAccount: (username: string) => Promise<void>;
}) {
  const [open, setOpen] = useState(false);
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open]);

  const submit = async () => {
    setError(null);
    try {
      await onAddAccount(name);
      setName("");
      setOpen(false);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  return (
    <div ref={box}>
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={account ? `Player ${account.username}` : "Player"}
        className="absolute rounded-full border border-white/40 transition-colors duration-150 hover:border-white/60"
        style={{ left: L.avatar.cx - L.avatar.ring / 2, top: L.avatar.cy - L.avatar.ring / 2, width: L.avatar.ring, height: L.avatar.ring }}
      >
        <span className="grid h-full w-full place-items-center overflow-hidden rounded-full bg-[#151920]">
          <SteveHead width={L.avatar.headW} height={L.avatar.headH} />
        </span>
      </button>
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-label="Account menu"
        className="absolute grid place-items-center text-[#c6c9d2] transition-colors duration-150 hover:text-white"
        style={{ left: L.chevron.cx - 7, top: L.chevron.cy - 7, width: 14, height: 14 }}
      >
        <ChevronIcon size={14} />
      </button>

      <AnimatePresence>
        {open && (
          <motion.div
            role="menu"
            initial={{ opacity: 0, y: -4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.16, ease: [0.2, 0.8, 0.2, 1] }}
            className="absolute w-[248px] rounded-xl border border-[color:var(--border)] bg-[#0d0f14]/95 p-3 text-[13px] shadow-[0_18px_40px_rgba(0,0,0,0.5)]"
            style={{ right: 62, top: 112 }}
          >
            <div className="mb-2 flex items-center gap-2 px-1">
              <span className="grid h-7 w-7 place-items-center overflow-hidden rounded-full border border-white/20"><SteveHead width={26} height={26} /></span>
              <div className="leading-tight">
                <div className="text-white">{account ? account.username : "No account"}</div>
                <div className="text-[11px] text-dim">{account ? `${account.kind} account` : "add one below"}</div>
              </div>
            </div>
            <div className="my-2 h-px bg-white/10" />
            <label className="block px-1 text-[11px] uppercase tracking-wider text-dim" htmlFor="new-account">
              Add offline account
            </label>
            <div className="mt-1 flex gap-2">
              <input
                id="new-account"
                value={name}
                onChange={(e) => setName(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && submit()}
                placeholder="Username"
                className="min-w-0 flex-1 rounded-md border border-white/15 bg-black/40 px-2 py-1.5 text-white placeholder:text-dim focus:border-[color:var(--accent)] focus:outline-none"
              />
              <button type="button" onClick={submit} className="rounded-md bg-[color:var(--accent)] px-2.5 py-1.5 text-[12px] font-medium text-[#0b1a0e] hover:brightness-105">
                Add
              </button>
            </div>
            {error && <p className="mt-1.5 px-1 text-[11px] text-red-300">{error}</p>}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
