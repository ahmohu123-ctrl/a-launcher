import { useState } from "react";
import { motion } from "framer-motion";
import { api, type Instance, type VersionInfo } from "../ipc/api";

const LOADERS: { id: "fabric" | "forge" | "neoforge"; label: string; supported: boolean }[] = [
  { id: "fabric", label: "Fabric", supported: true },
  { id: "forge", label: "Forge", supported: false },
  { id: "neoforge", label: "NeoForge", supported: false },
];

/**
 * New profile, opened from the Mods page's Create button and from Install when no
 * profile exists. Same glass surface and type as the rest of the app: it is a panel
 * over the world, not a separate window.
 */
export function CreateProfile({
  versions,
  onClose,
  onCreated,
  onError,
}: {
  versions: VersionInfo[];
  onClose: () => void;
  onCreated: (p: Instance) => void;
  onError: (message: string) => void;
}) {
  const [name, setName] = useState("");
  const [version, setVersion] = useState(versions[0]?.id ?? "26.4.1");
  const [loader, setLoader] = useState<"fabric" | "forge" | "neoforge">("fabric");
  const [busy, setBusy] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);

  const submit = async () => {
    setLocalError(null);
    if (name.trim().length < 2) {
      setLocalError("Give the profile a name.");
      return;
    }
    if (loader !== "fabric") {
      setLocalError("Only Fabric profiles can be launched so far. Forge and NeoForge installers are not built yet.");
      return;
    }
    setBusy(true);
    try {
      const created = await api.createProfile({ name: name.trim(), gameVersion: version, loader });
      onCreated(created);
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      setLocalError(message);
      onError(message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.16 }}
      className="absolute inset-0 z-30 grid place-items-center"
      style={{ background: "rgba(4,5,8,0.35)" }}
      onClick={onClose}
    >
      <motion.div
        initial={{ opacity: 0, y: 8, scale: 0.99 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        exit={{ opacity: 0, y: 8, scale: 0.99 }}
        transition={{ duration: 0.2, ease: [0.2, 0.8, 0.2, 1] }}
        onClick={(e) => e.stopPropagation()}
        className="w-[440px] rounded-2xl border border-[color:var(--border)] p-5"
        style={{ background: "rgba(10,12,16,0.82)", backdropFilter: "blur(18px)" }}
        role="dialog"
        aria-modal="true"
        aria-label="New profile"
      >
        <h2 className="text-[17px] font-medium text-[color:var(--text)]">New profile</h2>
        <p className="mt-1 text-[12px] leading-[1.5] text-[color:var(--text-muted)]">
          The profile carries its Minecraft version and loader. Mods install into the active profile and are filtered
          by it.
        </p>

        <label className="mt-4 block text-[11px] uppercase tracking-[0.12em] text-[color:var(--text-dim)]">Name</label>
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Name this profile"
          autoFocus
          className="mt-1 h-9 w-full rounded-lg border border-[color:var(--border)] bg-[color:var(--surface)] px-3 text-[13px] text-[color:var(--text)] outline-none placeholder:text-[color:var(--text-dim)] focus:border-white/30"
        />

        <label className="mt-3 block text-[11px] uppercase tracking-[0.12em] text-[color:var(--text-dim)]">Version</label>
        <select
          value={version}
          onChange={(e) => setVersion(e.target.value)}
          className="mt-1 h-9 w-full rounded-lg border border-[color:var(--border)] bg-[color:var(--surface)] px-3 text-[13px] text-[color:var(--text)] outline-none focus:border-white/30"
        >
          {versions.map((v) => (
            <option key={v.id} value={v.id} className="bg-[#0d0f14]">
              {v.id} · {v.kind}
            </option>
          ))}
        </select>

        <label className="mt-3 block text-[11px] uppercase tracking-[0.12em] text-[color:var(--text-dim)]">Loader</label>
        <div className="mt-1 grid grid-cols-3 gap-1.5">
          {LOADERS.map((l) => {
            const active = loader === l.id;
            return (
              <button
                key={l.id}
                type="button"
                onClick={() => setLoader(l.id)}
                aria-pressed={active}
                className={`h-9 rounded-lg border text-[12.5px] transition-colors ${
                  active
                    ? "border-[color:var(--accent)]/50 bg-[color:var(--accent)]/12 text-white"
                    : "border-[color:var(--border-soft)] text-[color:var(--text-muted)] hover:border-white/25 hover:text-white"
                }`}
                style={{ background: active ? undefined : "var(--surface)" }}
              >
                {l.label}
                {!l.supported && <span className="ml-1 text-[9.5px] text-[color:var(--text-dim)]">soon</span>}
              </button>
            );
          })}
        </div>
        {loader !== "fabric" && (
          <p className="mt-2 text-[11px] leading-[1.45] text-[#e5c07b]">
            Forge and NeoForge installers are not implemented yet, so a profile on them could not launch. Creating a
            Fabric profile is the supported path today.
          </p>
        )}

        {localError && <p className="mt-3 text-[11.5px] leading-[1.45] text-[#e5a3a3]">{localError}</p>}

        <div className="mt-4 flex items-center justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="h-8 rounded-lg border border-[color:var(--border)] px-3 text-[12px] text-[color:var(--text-muted)] transition-colors hover:border-white/25 hover:text-white"
          >
            Cancel
          </button>
          <button
            type="button"
            onClick={() => void submit()}
            disabled={busy}
            className="h-8 rounded-lg border border-[color:var(--accent)]/45 bg-[color:var(--accent)]/15 px-4 text-[12px] text-[color:var(--accent)] transition-colors hover:bg-[color:var(--accent)]/22 disabled:opacity-60"
          >
            {busy ? "Creating…" : "Create"}
          </button>
        </div>
      </motion.div>
    </motion.div>
  );
}
