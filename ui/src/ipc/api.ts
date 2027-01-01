import { invoke } from "@tauri-apps/api/core";
import { FIXTURE_ACCOUNT, FIXTURE_INSTANCES, FIXTURE_VERSIONS } from "./fixtures";
import MODS_FIXTURE from "./modsFixture.json";

export type Instance = {
  id: string;
  name: string;
  gameVersion: string;
  loader: string;
  loaderVersion: string | null;
  lastPlayedAt: string | null;
};

export type Account = { username: string; uuid: string; kind: "offline" | "microsoft" };
export type VersionInfo = { id: string; kind: string };
export type LaunchOutcome = { ok: true } | { ok: false; reason: string };
export type WindowAction = "minimize" | "maximize" | "close";

export type NewProfile = { name: string; gameVersion: string; loader: "fabric" };

export type ModHit = {
  projectId: string;
  slug: string;
  title: string;
  description: string;
  iconUrl: string | null;
  downloads: number;
  follows: number;
  categories: string[];
  author: string | null;
  versionNumber: string | null;
  installed: boolean;
};

export type ModSearchResult = {
  hits: ModHit[];
  totalHits: number;
  offset: number;
  limit: number;
  gameVersion: string;
  loader: string;
  instanceId: string;
};

export type ModQuery = { query: string; category: string | null; sort: string; offset?: number; limit?: number };

export type InstalledMod = {
  id: string;
  projectId: string | null;
  versionId: string | null;
  fileName: string;
  source: "modrinth" | "local";
  enabled: boolean;
  installedAt: string;
};

export type ModUpdate = { projectId: string; fileName: string; latestVersionNumber: string };

export type InstallReport = {
  projectId: string;
  fileName: string;
  versionNumber: string;
  bytes: number;
  unmet: string[];
};

/**
 * The one boundary between the interface and the launcher.
 * Inside Tauri every call is an IPC command. Outside Tauri (design review in a
 * browser) the same calls are served from fixtures so the frame is real UI, not
 * a special build, and actions that would need a backend say so instead of
 * pretending.
 */
export interface LauncherApi {
  listInstances(): Promise<Instance[]>;
  listVersions(): Promise<VersionInfo[]>;
  currentAccount(): Promise<Account | null>;
  createOfflineAccount(username: string): Promise<Account>;
  activeInstance(): Promise<Instance | null>;
  setActiveInstance(instanceId: string): Promise<Instance>;
  createProfile(input: NewProfile): Promise<Instance>;
  setInstanceVersion(instanceId: string, version: string): Promise<void>;
  launch(instanceId: string): Promise<LaunchOutcome>;
  windowControl(action: WindowAction): Promise<void>;
  modsSearch(query: ModQuery): Promise<ModSearchResult>;
  modsInstall(projectId: string): Promise<InstallReport>;
  modsUninstall(fileName: string): Promise<void>;
  modsInstalled(): Promise<InstalledMod[]>;
  modsUpdates(): Promise<ModUpdate[]>;
  modsImportJar(fileName: string, bytes: Uint8Array): Promise<InstalledMod>;
}

export const inTauri = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in (window as unknown as Record<string, unknown>);

type InstanceDto = {
  id: string;
  name: string;
  game_version: string;
  loader: string;
  loader_version: string | null;
  last_played_at: string | null;
};

type ModHitDto = {
  project_id: string;
  slug: string;
  title: string;
  description: string;
  icon_url: string | null;
  downloads: number;
  follows: number;
  categories: string[];
  author: string | null;
  version_number: string | null;
  installed: boolean;
};

type ModSearchDto = {
  hits: ModHitDto[];
  total_hits: number;
  offset: number;
  limit: number;
  game_version: string;
  loader: string;
  instance_id: string;
};

type InstalledModDto = {
  id: string;
  project_id: string | null;
  version_id: string | null;
  file_name: string;
  source: string;
  enabled: boolean;
  installed_at: string;
};

const fromDto = (d: InstanceDto): Instance => ({
  id: d.id,
  name: d.name,
  gameVersion: d.game_version,
  loader: d.loader,
  loaderVersion: d.loader_version,
  lastPlayedAt: d.last_played_at,
});

const hitFromDto = (h: ModHitDto): ModHit => ({
  projectId: h.project_id,
  slug: h.slug,
  title: h.title,
  description: h.description,
  iconUrl: h.icon_url,
  downloads: h.downloads,
  follows: h.follows,
  categories: h.categories,
  author: h.author,
  versionNumber: h.version_number,
  installed: h.installed,
});

const modFromDto = (m: InstalledModDto): InstalledMod => ({
  id: m.id,
  projectId: m.project_id,
  versionId: m.version_id,
  fileName: m.file_name,
  source: m.source === "local" ? "local" : "modrinth",
  enabled: m.enabled,
  installedAt: m.installed_at,
});

const tauriApi: LauncherApi = {
  async listInstances() {
    const rows = await invoke<InstanceDto[]>("list_instances");
    return rows.map(fromDto);
  },
  async listVersions() {
    return invoke<VersionInfo[]>("list_versions");
  },
  async currentAccount() {
    return invoke<Account | null>("current_account");
  },
  async createOfflineAccount(username) {
    return invoke<Account>("create_offline_account", { username });
  },
  async activeInstance() {
    const row = await invoke<InstanceDto | null>("active_instance");
    return row ? fromDto(row) : null;
  },
  async setActiveInstance(instanceId) {
    return fromDto(await invoke<InstanceDto>("set_active_instance", { id: instanceId }));
  },
  async createProfile(input) {
    const row = await invoke<InstanceDto>("create_instance", {
      req: {
        name: input.name,
        game_version: input.gameVersion,
        loader: input.loader,
        loader_version: null,
        memory_mb: null,
        perf_profile: null,
      },
    });
    await invoke("set_active_instance", { id: row.id });
    return fromDto(row);
  },
  async setInstanceVersion(instanceId, version) {
    await invoke("set_instance_version", { instanceId, version });
  },
  async launch(instanceId) {
    try {
      await invoke("launch_instance", { instanceId });
      return { ok: true };
    } catch (e) {
      return { ok: false, reason: String(e) };
    }
  },
  async windowControl(action) {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    const win = getCurrentWindow();
    if (action === "minimize") await win.minimize();
    else if (action === "maximize") await win.toggleMaximize();
    else await win.close();
  },
  async modsSearch(query) {
    const dto = await invoke<ModSearchDto>("mods_search", {
      req: {
        query: query.query,
        category: query.category,
        sort: query.sort,
        offset: query.offset ?? 0,
        limit: query.limit ?? 8,
      },
    });
    return {
      hits: dto.hits.map(hitFromDto),
      totalHits: dto.total_hits,
      offset: dto.offset,
      limit: dto.limit,
      gameVersion: dto.game_version,
      loader: dto.loader,
      instanceId: dto.instance_id,
    };
  },
  async modsInstall(projectId) {
    const r = await invoke<{
      project_id: string;
      file_name: string;
      version_number: string;
      bytes: number;
      unmet: string[];
    }>("mods_install", { projectId });
    return {
      projectId: r.project_id,
      fileName: r.file_name,
      versionNumber: r.version_number,
      bytes: r.bytes,
      unmet: r.unmet,
    };
  },
  async modsUninstall(fileName) {
    await invoke("mods_uninstall", { fileName });
  },
  async modsInstalled() {
    return (await invoke<InstalledModDto[]>("mods_installed")).map(modFromDto);
  },
  async modsUpdates() {
    const rows = await invoke<{ project_id: string; file_name: string; latest_version_number: string }[]>("mods_updates");
    return rows.map((r) => ({ projectId: r.project_id, fileName: r.file_name, latestVersionNumber: r.latest_version_number }));
  },
  async modsImportJar(fileName, bytes) {
    return modFromDto(
      await invoke<InstalledModDto>("mods_import_jar_bytes", { fileName, bytes: Array.from(bytes) })
    );
  },
};

/**
 * Fixture-backed adapter for the browser. The mod list is a real Modrinth response
 * captured for Minecraft 26.4.1 + Fabric, so the frame shows real projects, real
 * version strings and real download counts. Installs are local to the page.
 */
function browserApi(): LauncherApi {
  // `?profiles=none` reproduces a first run with no profile, so the empty-state and
  // "Install with no profile" paths can be reviewed in the same build.
  const noProfiles =
    typeof window !== "undefined" && new URLSearchParams(window.location.search).get("profiles") === "none";
  let instances = (noProfiles ? [] : FIXTURE_INSTANCES).map((i) => ({ ...i }));
  let account: Account | null = { ...FIXTURE_ACCOUNT };
  let activeId: string | null = instances[0]?.id ?? null;
  const previewVersion = "26.4.1";
  const installed = new Set<string>();
  const fixture = MODS_FIXTURE as {
    game_version: string;
    loader: string;
    total_hits: number;
    hits: {
      project_id: string;
      slug: string;
      title: string;
      description: string;
      icon_url: string | null;
      downloads: number;
      follows: number;
      categories: string[];
      author: string | null;
      version_number: string | null;
    }[];
  };
  const active = () => instances.find((i) => i.id === activeId) ?? null;
  return {
    async listInstances() {
      return instances;
    },
    async listVersions() {
      return FIXTURE_VERSIONS;
    },
    async currentAccount() {
      return account;
    },
    async createOfflineAccount(username) {
      const clean = username.trim();
      if (clean.length < 3 || clean.length > 16) throw new Error("A username must be 3 to 16 characters.");
      account = { username: clean, uuid: "offline", kind: "offline" };
      return account;
    },
    async activeInstance() {
      return active();
    },
    async setActiveInstance(instanceId) {
      const found = instances.find((i) => i.id === instanceId);
      if (!found) throw new Error("No such profile.");
      activeId = instanceId;
      return found;
    },
    async createProfile(input) {
      const clean = input.name.trim();
      if (clean.length < 2) throw new Error("Give the profile a name.");
      if (instances.some((i) => i.name.toLowerCase() === clean.toLowerCase())) {
        throw new Error("A profile with that name already exists.");
      }
      const row: Instance = {
        id: `inst-${instances.length + 1}`,
        name: clean,
        gameVersion: input.gameVersion,
        loader: input.loader,
        loaderVersion: null,
        lastPlayedAt: null,
      };
      instances = [...instances, row];
      activeId = row.id;
      return row;
    },
    async setInstanceVersion(instanceId, version) {
      instances = instances.map((i) => (i.id === instanceId ? { ...i, gameVersion: version } : i));
    },
    async launch() {
      return { ok: false, reason: "The launcher backend is not running in this preview, so nothing was launched." };
    },
    async windowControl() {},
    async modsSearch(query) {
      const cur = active();
      const text = query.query.trim().toLowerCase();
      const hits = fixture.hits
        .filter((h) => !text || h.title.toLowerCase().includes(text) || h.description.toLowerCase().includes(text))
        .filter((h) => !query.category || h.categories.includes(query.category))
        .sort((a, b) => (query.sort === "follows" ? b.follows - a.follows : b.downloads - a.downloads))
        .map((h) => ({
          projectId: h.project_id,
          slug: h.slug,
          title: h.title,
          description: h.description,
          iconUrl: h.icon_url,
          downloads: h.downloads,
          follows: h.follows,
          categories: h.categories,
          author: h.author,
          versionNumber: h.version_number,
          installed: installed.has(h.project_id),
        }));
      return {
        hits,
        totalHits: text || query.category ? hits.length : fixture.total_hits,
        offset: 0,
        limit: hits.length,
        gameVersion: cur ? cur.gameVersion : previewVersion,
        loader: cur ? cur.loader : "fabric",
        instanceId: cur ? cur.id : "",
      };
    },
    async modsInstall(projectId) {
      const hit = fixture.hits.find((h) => h.project_id === projectId);
      if (!hit) throw new Error("That mod is not in the preview list.");
      installed.add(projectId);
      return {
        projectId,
        fileName: `${hit.slug}.jar`,
        versionNumber: hit.version_number ?? "",
        bytes: 0,
        unmet: [],
      };
    },
    async modsUninstall(fileName) {
      const hit = fixture.hits.find((h) => `${h.slug}.jar` === fileName);
      if (hit) installed.delete(hit.project_id);
    },
    async modsInstalled() {
      return fixture.hits
        .filter((h) => installed.has(h.project_id))
        .map((h) => ({
          id: h.project_id,
          projectId: h.project_id,
          versionId: null,
          fileName: `${h.slug}.jar`,
          source: "modrinth" as const,
          enabled: true,
          installedAt: new Date().toISOString(),
        }));
    },
    async modsUpdates() {
      return [];
    },
    async modsImportJar(fileName) {
      return {
        id: fileName,
        projectId: null,
        versionId: null,
        fileName,
        source: "local" as const,
        enabled: true,
        installedAt: new Date().toISOString(),
      };
    },
  };
}

export const api: LauncherApi = inTauri() ? tauriApi : browserApi();
