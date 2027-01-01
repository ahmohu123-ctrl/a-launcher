import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { api, type Instance, type InstalledMod, type ModHit, type ModSearchResult, type ModUpdate, type VersionInfo } from "../ipc/api";
import { ChevronIcon } from "../components/icons";
import { CreateProfile } from "./CreateProfile";

/** Geometry measured from the Mods reference (39131, 1344x756) and mapped into 1440x810. */
const M = {
  content: { left: 118, top: 88, width: 1264 },
  title: { size: 26 },
  subtitle: { size: 15 },
  desc: { top: 122, size: 12 },
  search: { left: 557, top: 6, width: 616, height: 33 },
  tabs: { top: 74, height: 28 },
  sort: { width: 132, height: 28 },
  add: { width: 176, height: 28 },
  create: { width: 96, height: 28 },
  pills: { top: 126, height: 28 },
  grid: { top: 180, cardH: 150, gapX: 20, gapY: 23, cols: 4, viewportH: 356 },
} as const;

const CATEGORIES: { label: string; facet: string | null }[] = [
  { label: "All", facet: null },
  { label: "Performance", facet: "optimization" },
  { label: "Shaders", facet: "shaders" },
  { label: "World / Exploration", facet: "worldgen" },
  { label: "UI & Utility", facet: "utility" },
  { label: "Tech", facet: "technology" },
  { label: "Magic", facet: "magic" },
];

const SORTS = [
  { id: "downloads", label: "Popularity" },
  { id: "follows", label: "Followers" },
  { id: "newest", label: "Newest" },
];

type TabId = "explore" | "categories" | "installed" | "updates";

function pretty(category: string): string {
  if (category === "worldgen") return "World";
  return category.charAt(0).toUpperCase() + category.slice(1);
}

function count(n: number): string {
  if (n >= 1_000_000_000) return `${(n / 1_000_000_000).toFixed(1)}B`;
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`;
  return String(n);
}

const LOADER_LABEL: Record<string, string> = { fabric: "Fabric", vanilla: "Vanilla" };

export function Mods({
  profile,
  versions,
  onProfileChange,
  onToast,
}: {
  profile: Instance | null;
  versions: VersionInfo[];
  onProfileChange: (p: Instance) => void;
  onToast: (msg: string) => void;
}) {
  const [tab, setTab] = useState<TabId>("explore");
  const [query, setQuery] = useState("");
  const [debounced, setDebounced] = useState("");
  const [category, setCategory] = useState<string | null>(null);
  const [sort, setSort] = useState("downloads");
  const [sortOpen, setSortOpen] = useState(false);
  const [result, setResult] = useState<ModSearchResult | null>(null);
  const [installed, setInstalled] = useState<InstalledMod[]>([]);
  const [updates, setUpdates] = useState<ModUpdate[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const fileInput = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const [rail, setRail] = useState({ height: 0, top: 0, visible: false });
  const [railHover, setRailHover] = useState(false);
  const drag = useRef<{ startY: number; startScroll: number } | null>(null);

  const syncRail = useCallback(() => {
    const el = listRef.current;
    if (!el) return;
    const ratio = el.clientHeight / Math.max(el.scrollHeight, 1);
    const height = Math.max(28, Math.round(el.clientHeight * ratio));
    const top = Math.round((el.scrollTop / Math.max(el.scrollHeight - el.clientHeight, 1)) * (el.clientHeight - height));
    setRail({ height, top, visible: el.scrollHeight > el.clientHeight + 1 });
  }, []);

  useEffect(() => {
    syncRail();
    const el = listRef.current;
    if (!el) return;
    const ro = new ResizeObserver(syncRail);
    ro.observe(el);
    return () => ro.disconnect();
  }, [syncRail, tab, result, installed.length, updates.length]);

  useEffect(() => {
    const t = setTimeout(() => setDebounced(query), 300);
    return () => clearTimeout(t);
  }, [query]);

  const refreshInstalled = useCallback(async () => {
    if (!profile) {
      setInstalled([]);
      setUpdates([]);
      return;
    }
    try {
      const [mods, ups] = await Promise.all([api.modsInstalled(), api.modsUpdates()]);
      setInstalled(mods);
      setUpdates(ups);
    } catch (e) {
      onToast(e instanceof Error ? e.message : String(e));
    }
  }, [profile, onToast]);

  // Browsing is scoped to the active profile: every request carries its version and
  // loader, so the list can never show a mod that does not exist for them.
  useEffect(() => {
    let alive = true;
    setLoading(true);
    setError(null);
    api
      .modsSearch({ query: debounced, category, sort, limit: 24 })
      .then((r) => {
        if (alive) setResult(r);
      })
      .catch((e: unknown) => {
        if (alive) setError(e instanceof Error ? e.message : String(e));
      })
      .finally(() => {
        if (alive) setLoading(false);
      });
    return () => {
      alive = false;
    };
  }, [profile, debounced, category, sort]);

  useEffect(() => {
    void refreshInstalled();
  }, [refreshInstalled]);

  const install = useCallback(
    async (hit: ModHit) => {
      if (!profile) {
        setShowCreate(true);
        onToast("No profile yet. Create one and mods will install into it.");
        return;
      }
      setBusy(hit.projectId);
      try {
        const report = await api.modsInstall(hit.projectId);
        await refreshInstalled();
        onToast(
          report.unmet.length > 0
            ? `Installed ${hit.title} ${report.versionNumber}. ${report.unmet[0]}`
            : `Installed ${hit.title} ${report.versionNumber} into ${profile.name}.`
        );
      } catch (e) {
        onToast(e instanceof Error ? e.message : String(e));
      } finally {
        setBusy(null);
      }
    },
    [profile, refreshInstalled, onToast]
  );

  const remove = useCallback(
    async (fileName: string) => {
      setBusy(fileName);
      try {
        await api.modsUninstall(fileName);
        await refreshInstalled();
        onToast(`Removed ${fileName}.`);
      } catch (e) {
        onToast(e instanceof Error ? e.message : String(e));
      } finally {
        setBusy(null);
      }
    },
    [refreshInstalled, onToast]
  );

  const importJar = useCallback(
    async (file: File) => {
      if (!profile) {
        setShowCreate(true);
        onToast("No profile yet. Create one and mods will install into it.");
        return;
      }
      try {
        const bytes = new Uint8Array(await file.arrayBuffer());
        await api.modsImportJar(file.name, bytes);
        await refreshInstalled();
        onToast(`Added ${file.name}. Its compatibility is unverified: it is a local jar.`);
      } catch (e) {
        onToast(e instanceof Error ? e.message : String(e));
      }
    },
    [profile, refreshInstalled, onToast]
  );

  const tabs: { id: TabId; label: string; badge?: number }[] = useMemo(
    () => [
      { id: "explore", label: "Explore / Discover" },
      { id: "categories", label: "Categories" },
      { id: "installed", label: "Installed", badge: installed.length },
      { id: "updates", label: "Updates", badge: updates.length },
    ],
    [installed.length, updates.length]
  );

  const cards = result?.hits ?? [];

  return (
    <div
      className="absolute"
      style={{ left: M.content.left, top: M.content.top, width: M.content.width }}
    >
      {/* Title block */}
      <div className="flex items-baseline gap-4">
        <h1 className="font-semibold tracking-[-0.01em] text-[color:var(--text)]" style={{ fontSize: M.title.size }}>
          Mods
        </h1>
        <span className="text-[color:var(--text-muted)]" style={{ fontSize: M.subtitle.size }}>
          Browse &amp; Install Mods
        </span>
      </div>
      <p className="mt-1 text-[color:var(--text-dim)]" style={{ fontSize: M.desc.size }}>
        Explore mods for Minecraft with Fabric and Forge compatibility.
      </p>

      {/* Search */}
      <div
        className="absolute flex items-center border border-[color:var(--border)]"
        style={{
          left: M.search.left,
          top: M.search.top,
          width: M.search.width,
          height: M.search.height,
          borderRadius: 10,
          background: "var(--surface)",
        }}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" className="ml-3 text-[color:var(--text-dim)]">
          <circle cx="11" cy="11" r="6.5" stroke="currentColor" strokeWidth="1.8" />
          <path d="m16 16 4 4" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
        </svg>
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={`Search mods for ${profile ? `${profile.gameVersion} · ${LOADER_LABEL[profile.loader] ?? profile.loader}` : "your profile"} · e.g. shaders, performance, minimap`}
          className="h-full w-full bg-transparent px-2.5 text-[12.5px] text-[color:var(--text)] outline-none placeholder:text-[color:var(--text-dim)]"
        />
      </div>

      {/* One glass panel behind the tab strip and the pills, not two slabs: the
          reference reads as a single soft scrim under the chrome. Alpha is measured
          against it (mean luminance over the same regions), not picked by eye. */}
      <div
        aria-hidden
        className="pointer-events-none absolute rounded-[12px]"
        style={{
          left: -12,
          top: M.tabs.top - 8,
          width: M.content.width + 24,
          height: M.pills.top + M.pills.height - M.tabs.top + 16,
          background: "rgba(6,7,11,0.22)",
          backdropFilter: "blur(8px)",
        }}
      />

      {/* Tabs + actions */}
      <div className="absolute flex items-center justify-between" style={{ top: M.tabs.top, height: M.tabs.height, width: M.content.width }}>
        <div className="flex items-center gap-1">
          {tabs.map((t) => {
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setTab(t.id)}
                className={`relative flex items-center gap-1.5 rounded-md px-3 text-[12.5px] transition-colors ${
                  active ? "text-[color:var(--text)]" : "text-[color:var(--text-muted)] hover:text-white"
                }`}
                style={{ height: M.tabs.height }}
              >
                <TabGlyph id={t.id} active={active} />
                <span>{t.label}</span>
                {t.badge !== undefined && <span className="text-[11px] text-[color:var(--text-dim)]">({t.badge})</span>}
                {active && (
                  <motion.span
                    layoutId="mods-tab-underline"
                    className="absolute inset-x-2 -bottom-[1px] h-[2px] rounded-full bg-[color:var(--accent)]"
                    transition={{ duration: 0.18, ease: [0.2, 0.8, 0.2, 1] }}
                  />
                )}
              </button>
            );
          })}
        </div>

        <div className="flex items-center gap-2">
          <div className="relative">
            <button
              type="button"
              onClick={() => setSortOpen((v) => !v)}
              aria-haspopup="listbox"
              aria-expanded={sortOpen}
              className="flex items-center justify-between border border-[color:var(--border)] px-2.5 text-[12px] text-[color:var(--text)] transition-colors hover:border-white/25"
              style={{ width: M.sort.width, height: M.sort.height, borderRadius: 8, background: "var(--surface)" }}
            >
              <span>{SORTS.find((s) => s.id === sort)?.label ?? "Popularity"}</span>
              <ChevronIcon size={12} />
            </button>
            <AnimatePresence>
              {sortOpen && (
                <motion.ul
                  role="listbox"
                  initial={{ opacity: 0, y: 4 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: 4 }}
                  transition={{ duration: 0.14 }}
                  className="absolute right-0 top-full z-20 mt-1 w-[132px] rounded-lg border border-[color:var(--border)] bg-[#0d0f14]/95 p-1 text-[12px] shadow-[0_18px_40px_rgba(0,0,0,0.5)]"
                >
                  {SORTS.map((s) => (
                    <li key={s.id}>
                      <button
                        type="button"
                        role="option"
                        aria-selected={sort === s.id}
                        onClick={() => {
                          setSort(s.id);
                          setSortOpen(false);
                        }}
                        className={`w-full rounded px-2 py-1 text-left hover:bg-white/8 ${sort === s.id ? "text-white" : "text-muted"}`}
                      >
                        {s.label}
                      </button>
                    </li>
                  ))}
                </motion.ul>
              )}
            </AnimatePresence>
          </div>

          <button
            type="button"
            onClick={() => fileInput.current?.click()}
            className="flex items-center gap-1.5 border border-[color:var(--border)] px-2.5 text-[12px] text-[color:var(--text)] transition-colors hover:border-white/25"
            style={{ width: M.add.width, height: M.add.height, borderRadius: 8, background: "var(--surface)" }}
          >
            <span className="text-[color:var(--text-muted)]">+</span>
            <span>Add Custom Mod (.jar)</span>
          </button>

          <button
            type="button"
            onClick={() => setShowCreate(true)}
            className="border border-[color:var(--border)] text-[12px] text-[color:var(--text)] transition-colors hover:border-white/25"
            style={{ width: M.create.width, height: M.create.height, borderRadius: 8, background: "var(--surface)" }}
          >
            Create
          </button>
          <input
            ref={fileInput}
            type="file"
            accept=".jar"
            className="hidden"
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (file) void importJar(file);
              e.target.value = "";
            }}
          />
        </div>
      </div>

      {/* Category filters */}
      <div className="absolute flex items-center gap-1.5" style={{ top: M.pills.top, height: M.pills.height }}>
        {CATEGORIES.map((c) => {
          const active = category === c.facet;
          return (
            <button
              key={c.label}
              type="button"
              onClick={() => {
                setCategory(c.facet);
                setTab("explore");
              }}
              className={`rounded-full border px-3 text-[11.5px] transition-colors ${
                active
                  ? "border-[color:var(--accent)]/50 text-white"
                  : "border-[color:var(--border-soft)] text-[color:var(--text-muted)] hover:border-white/20 hover:text-white"
              }`}
              style={{
                height: M.pills.height,
                // Each pill carries its own floor. The scrim alone is not enough over a
                // bright cloud, and the wallpaper is going to change.
                background: active
                  ? "linear-gradient(0deg, rgba(147,227,158,0.20), rgba(147,227,158,0.20)), rgba(8,9,13,0.72)"
                  : "rgba(8,9,13,0.72)",
              }}
            >
              {c.label}
            </button>
          );
        })}
      </div>

      {/* Content */}
      <div
        ref={listRef}
        className="mods-scroll absolute"
        onScroll={syncRail}
        onPointerEnter={() => setRailHover(true)}
        onPointerLeave={() => setRailHover(false)}
        style={{ top: M.grid.top, width: M.content.width, height: M.grid.viewportH }}
      >
        {!profile && tab === "explore" && (
          <div className="mb-2 flex items-center justify-between rounded-lg border border-[color:var(--border-soft)] px-3 py-1.5" style={{ background: "rgba(8,9,13,0.55)" }}>
            <p className="text-[11.5px] text-[color:var(--text-muted)]">
              No profile yet. Browsing {result?.gameVersion ?? "the latest release"} · Fabric. Install will ask you to
              create a profile first.
            </p>
            <button type="button" onClick={() => setShowCreate(true)} className="text-[11.5px] text-[color:var(--accent)]">
              Create profile
            </button>
          </div>
        )}
        {tab === "explore" ? (
          <>
            {error && <p className="mb-3 text-[12px] text-[#e5a3a3]">{error}</p>}
            {loading && cards.length === 0 && <p className="text-[12px] text-[color:var(--text-dim)]">Searching Modrinth for {result?.gameVersion ?? "the latest release"} · {LOADER_LABEL[result?.loader ?? "fabric"] ?? "Fabric"}…</p>}
            {!loading && !error && cards.length === 0 && (
              <EmptyState
                title="No mods match"
                body={`Nothing on Modrinth matches that for Minecraft ${result?.gameVersion ?? "the latest release"} on ${LOADER_LABEL[result?.loader ?? "fabric"] ?? "Fabric"}.`}
                action="Clear filters"
                onAction={() => {
                  setQuery("");
                  setCategory(null);
                }}
              />
            )}
            <div
              className="grid"
              style={{
                gridTemplateColumns: `repeat(${M.grid.cols}, minmax(0, 1fr))`,
                columnGap: M.grid.gapX,
                rowGap: M.grid.gapY,
              }}
            >
              {cards.map((hit) => (
                <ModCard
                  key={hit.projectId}
                  hit={hit}
                  busy={busy === hit.projectId}
                  onInstall={() => void install(hit)}
                />
              ))}
            </div>
          </>
        ) : tab === "categories" ? (
          <div className="grid grid-cols-4 gap-3">
            {CATEGORIES.filter((c) => c.facet).map((c) => (
              <button
                key={c.label}
                type="button"
                onClick={() => {
                  setCategory(c.facet);
                  setTab("explore");
                }}
                className="flex h-[62px] items-center justify-between rounded-xl border border-[color:var(--border-soft)] px-4 text-left text-[13px] text-[color:var(--text)] transition-colors hover:border-white/25"
                style={{ background: "var(--surface)" }}
              >
                <span>{c.label}</span>
                <ChevronIcon size={12} />
              </button>
            ))}
          </div>
        ) : !profile ? (
          <EmptyState
            title="No profile yet"
            body="Installed mods belong to a profile. Create one and they will show up here."
            action="Create profile"
            onAction={() => setShowCreate(true)}
          />
        ) : tab === "installed" ? (
          installed.length === 0 ? (
            <EmptyState
              title="Nothing installed"
              body={`${profile.name} has no mods in its mods folder yet.`}
              action="Browse mods"
              onAction={() => setTab("explore")}
            />
          ) : (
            <ul className="flex flex-col gap-2">
              {installed.map((m) => (
                <li
                  key={m.id}
                  className="flex items-center justify-between rounded-xl border border-[color:var(--border-soft)] px-4 py-2.5"
                  style={{ background: "var(--surface)" }}
                >
                  <div>
                    <p className="text-[13px] text-[color:var(--text)]">{m.fileName}</p>
                    <p className="text-[11px] text-[color:var(--text-dim)]">
                      {m.source === "modrinth" ? "Modrinth" : "Local jar"} · {m.enabled ? "enabled" : "disabled"}
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => void remove(m.fileName)}
                      disabled={busy === m.fileName}
                      className="rounded-lg border border-[color:var(--border)] px-3 py-1 text-[11.5px] text-[color:var(--text-muted)] transition-colors hover:border-white/25 hover:text-white"
                    >
                      Uninstall
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          )
        ) : updates.length === 0 ? (
          <EmptyState
            title="Everything is current"
            body={`Every installed mod has a build for ${profile.gameVersion} on ${LOADER_LABEL[profile.loader] ?? profile.loader}.`}
            action="Back to explore"
            onAction={() => setTab("explore")}
          />
        ) : (
          <ul className="flex flex-col gap-2">
            {updates.map((u) => (
              <li
                key={u.projectId}
                className="flex items-center justify-between rounded-xl border border-[color:var(--border-soft)] px-4 py-2.5"
                style={{ background: "var(--surface)" }}
              >
                <div>
                  <p className="text-[13px] text-[color:var(--text)]">{u.fileName}</p>
                  <p className="text-[11px] text-[color:var(--text-dim)]">newer build available: {u.latestVersionNumber}</p>
                </div>
                <button
                  type="button"
                  onClick={() => void install({ projectId: u.projectId } as ModHit)}
                  className="rounded-lg border border-[color:var(--border)] px-3 py-1 text-[11.5px] text-[color:var(--text)] transition-colors hover:border-white/25"
                >
                  Update
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>

      {rail.visible && (
        <div
          aria-hidden
          className="absolute rounded-full"
          style={{
            left: M.content.width + 4,
            top: M.grid.top,
            width: 5,
            height: M.grid.viewportH,
            background: "transparent",
            opacity: railHover ? 1 : 0.55,
            transition: "opacity 140ms ease",
          }}
        >
          <div
            role="scrollbar"
            aria-orientation="vertical"
            aria-valuenow={Math.round((rail.top / Math.max(M.grid.viewportH - rail.height, 1)) * 100)}
            onPointerDown={(e) => {
              const el = listRef.current;
              if (!el) return;
              drag.current = { startY: e.clientY, startScroll: el.scrollTop };
              (e.target as HTMLElement).setPointerCapture(e.pointerId);
            }}
            onPointerMove={(e) => {
              const el = listRef.current;
              if (!el || !drag.current) return;
              const scale = (el.scrollHeight - el.clientHeight) / Math.max(el.clientHeight - rail.height, 1);
              el.scrollTop = drag.current.startScroll + (e.clientY - drag.current.startY) * scale;
            }}
            onPointerUp={() => {
              drag.current = null;
            }}
            className="absolute w-[5px] cursor-pointer rounded-full"
            style={{
              top: rail.top,
              height: rail.height,
              background: railHover ? "rgba(147,227,158,0.55)" : "rgba(147,227,158,0.30)",
              transition: "background 140ms ease",
            }}
          />
        </div>
      )}

      <AnimatePresence>
        {showCreate && (
          <CreateProfile
            versions={versions}
            onClose={() => setShowCreate(false)}
            onCreated={(p) => {
              setShowCreate(false);
              onProfileChange(p);
              setTab("explore");
              onToast(`Profile ${p.name} created and set active.`);
            }}
            onError={(m) => onToast(m)}
          />
        )}
      </AnimatePresence>
    </div>
  );
}

function TabGlyph({ id, active }: { id: TabId; active: boolean }) {
  const color = active ? "var(--accent)" : "currentColor";
  const common = { width: 13, height: 13, viewBox: "0 0 24 24", fill: "none" } as const;
  if (id === "explore")
    return (
      <svg {...common} style={{ color }}>
        <circle cx="12" cy="12" r="8.5" stroke="currentColor" strokeWidth="1.7" />
        <path d="m15 9-2 4-4 2 2-4z" fill="currentColor" />
      </svg>
    );
  if (id === "categories")
    return (
      <svg {...common} style={{ color }}>
        <rect x="3.5" y="3.5" width="7" height="7" rx="1.5" stroke="currentColor" strokeWidth="1.7" />
        <rect x="13.5" y="3.5" width="7" height="7" rx="1.5" stroke="currentColor" strokeWidth="1.7" />
        <rect x="3.5" y="13.5" width="7" height="7" rx="1.5" stroke="currentColor" strokeWidth="1.7" />
        <rect x="13.5" y="13.5" width="7" height="7" rx="1.5" stroke="currentColor" strokeWidth="1.7" />
      </svg>
    );
  if (id === "installed")
    return (
      <svg {...common} style={{ color }}>
        <path d="M4 8.5 12 4l8 4.5v7L12 20l-8-4.5z" stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round" />
        <path d="M4 8.5 12 13l8-4.5M12 13v7" stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round" />
      </svg>
    );
  return (
    <svg {...common} style={{ color }}>
      <path d="M20 12a8 8 0 1 1-2.3-5.6" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" />
      <path d="M20 4v4h-4" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

function ModCard({ hit, busy, onInstall }: { hit: ModHit; busy: boolean; onInstall: () => void }) {
  const label = hit.categories.find((c) => !["fabric", "forge", "neoforge", "quilt", "babric", "library"].includes(c));
  return (
    <motion.article
      whileHover={{ y: -2 }}
      transition={{ duration: 0.15, ease: [0.2, 0.8, 0.2, 1] }}
      className="flex flex-col rounded-xl border border-[color:var(--border-soft)] p-3"
      style={{ height: M.grid.cardH, background: "rgba(58,62,76,0.37)", backdropFilter: "blur(6px)" }}
    >
      <div className="flex items-start gap-2.5">
        <div
          className="grid shrink-0 place-items-center overflow-hidden rounded-[9px] border border-white/10"
          style={{ width: 42, height: 42, background: "rgba(255,255,255,0.06)" }}
        >
          {hit.iconUrl ? (
            <img src={hit.iconUrl} alt="" className="h-full w-full object-cover" loading="lazy" />
          ) : (
            <span className="text-[11px] text-[color:var(--text-dim)]">{hit.title.slice(0, 2)}</span>
          )}
        </div>
        <div className="min-w-0">
          <p className="truncate text-[15px] font-medium text-[color:var(--text)]">{hit.title}</p>
          <p className="truncate text-[10.5px] text-[color:var(--text-dim)]">
            {label ? pretty(label) : "Mod"}
            {hit.versionNumber ? ` · v${hit.versionNumber}` : ""}
          </p>
        </div>
      </div>

      <p className="mt-2 line-clamp-2 text-[11px] leading-[1.35] text-[color:var(--text-muted)]">{hit.description}</p>

      <div className="mt-auto flex items-center justify-between">
        <div className="flex items-center gap-2.5 text-[10.5px] text-[color:var(--text-dim)]">
          <span className="flex items-center gap-1">
            <svg width="10" height="10" viewBox="0 0 24 24" fill="none">
              <path d="M12 4v11m0 0 4-4m-4 4-4-4M4 19h16" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
            {count(hit.downloads)} downloads
          </span>
          <span className="flex items-center gap-1" title="Modrinth followers">
            <svg width="10" height="10" viewBox="0 0 24 24" fill="none">
              <circle cx="12" cy="8" r="3.4" stroke="currentColor" strokeWidth="1.8" />
              <path d="M5 20c0-3.6 3.1-6 7-6s7 2.4 7 6" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
            </svg>
            {count(hit.follows)} followers
          </span>
        </div>
        <button
          type="button"
          onClick={onInstall}
          disabled={busy}
          className="h-[26px] rounded-[7px] border px-3 text-[11.5px] font-medium transition-colors"
          style={
            hit.installed
              ? { borderColor: "rgba(147,227,158,0.45)", background: "rgba(147,227,158,0.14)", color: "var(--accent)" }
              : { borderColor: "rgba(147,227,158,0.6)", background: "var(--accent)", color: "#0c1510" }
          }
        >
          {busy ? "Installing…" : hit.installed ? "Installed" : "Install"}
        </button>
      </div>
    </motion.article>
  );
}

function EmptyState({ title, body, action, onAction }: { title: string; body: string; action: string; onAction: () => void }) {
  return (
    <div className="flex h-[200px] flex-col items-start justify-center rounded-xl border border-[color:var(--border-soft)] px-6" style={{ background: "var(--surface)" }}>
      <p className="text-[14px] text-[color:var(--text)]">{title}</p>
      <p className="mt-1 max-w-[520px] text-[12px] leading-[1.5] text-[color:var(--text-muted)]">{body}</p>
      <button
        type="button"
        onClick={onAction}
        className="mt-3 rounded-lg border border-[color:var(--border)] px-3 py-1.5 text-[12px] text-[color:var(--text)] transition-colors hover:border-white/25"
      >
        {action}
      </button>
    </div>
  );
}
