import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import App from "../App";
import { api, type Account, type Instance } from "../ipc/api";

// The IPC boundary is the only thing stubbed. Everything below it - the screens,
// the Play bar, the create-profile panel, the toast - is the real component tree.
vi.mock("../ipc/api", () => {
  const mocked = {
    listInstances: vi.fn(),
    listVersions: vi.fn(),
    currentAccount: vi.fn(),
    createOfflineAccount: vi.fn(),
    activeInstance: vi.fn(),
    setActiveInstance: vi.fn(),
    createProfile: vi.fn(),
    setInstanceVersion: vi.fn(),
    launch: vi.fn(),
    windowControl: vi.fn(),
    modsSearch: vi.fn(),
    modsInstall: vi.fn(),
    modsUninstall: vi.fn(),
    modsInstalled: vi.fn(),
    modsUpdates: vi.fn(),
    modsImportJar: vi.fn(),
  };
  return { api: mocked, inTauri: () => false };
});

const m = api as unknown as Record<string, ReturnType<typeof vi.fn>>;

const profile: Instance = {
  id: "inst-1",
  name: "Survival",
  gameVersion: "26.4.1",
  loader: "fabric",
  loaderVersion: "0.20.1",
  lastPlayedAt: null,
};

const account: Account = { username: "Ahmed", uuid: "687cad8b-23fb-3b61-8792-5f1bfe64cb32", kind: "offline" };

const modHit = {
  projectId: "sodium",
  slug: "sodium",
  title: "Sodium",
  description: "Rendering engine",
  iconUrl: null,
  downloads: 1000,
  follows: 100,
  categories: ["optimization"],
  author: "jellysquid",
  versionNumber: "0.5.11",
  installed: false,
};

function baseState(overrides: { profiles?: Instance[]; account?: Account | null } = {}) {
  const profiles = overrides.profiles ?? [profile];
  const acc = overrides.account === undefined ? account : overrides.account;
  m.listInstances.mockResolvedValue(profiles);
  m.activeInstance.mockResolvedValue(profiles[0] ?? null);
  m.currentAccount.mockResolvedValue(acc);
  m.listVersions.mockResolvedValue([{ id: "26.4.1", kind: "release" }]);
  m.launch.mockResolvedValue({ ok: true });
  m.modsSearch.mockResolvedValue({
    hits: [modHit],
    totalHits: 1,
    offset: 0,
    limit: 24,
    gameVersion: "26.4.1",
    loader: "fabric",
    instanceId: "inst-1",
  });
  m.modsInstalled.mockResolvedValue([]);
  m.modsUpdates.mockResolvedValue([]);
}

const playButton = () => screen.getByRole("button", { name: "Play" });

async function renderLoaded() {
  render(<App />);
  await waitFor(() => expect(m.listInstances).toHaveBeenCalled());
}

beforeEach(() => {
  vi.clearAllMocks();
  baseState();
});

describe("Play", () => {
  it("launches the active profile when there is one", async () => {
    await renderLoaded();
    fireEvent.click(playButton());
    await waitFor(() => expect(m.launch).toHaveBeenCalledWith("inst-1"));
  });

  it("says what it needs instead of doing nothing when there is no profile", async () => {
    baseState({ profiles: [] });
    await renderLoaded();
    fireEvent.click(playButton());
    await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent(/create a profile first/i));
    expect(m.launch).not.toHaveBeenCalled();
    // and it takes him to the page that can create one
    expect(screen.getByRole("button", { name: "Mods" })).toHaveAttribute("aria-current", "page");
  });

  it("shows the launcher's own reason when a launch fails", async () => {
    m.launch.mockResolvedValue({ ok: false, reason: "Java 25 runtime is missing" });
    await renderLoaded();
    fireEvent.click(playButton());
    await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Java 25 runtime is missing"));
  });
});

describe("Mods", () => {
  it("opens from the sidebar and lists what the search returned", async () => {
    await renderLoaded();
    fireEvent.click(screen.getByRole("button", { name: "Mods" }));
    await waitFor(() => expect(m.modsSearch).toHaveBeenCalled());
    expect(await screen.findByText("Sodium")).toBeInTheDocument();
  });

  it("creates a profile and makes it the active one", async () => {
    const created: Instance = { ...profile, id: "inst-2", name: "Testing" };
    m.createProfile.mockResolvedValue(created);
    await renderLoaded();

    fireEvent.click(screen.getByRole("button", { name: "Mods" }));
    await waitFor(() => expect(m.modsSearch).toHaveBeenCalled());
    fireEvent.click(await screen.findByRole("button", { name: "Create" }));

    const dialog = await screen.findByRole("dialog", { name: "New profile" });
    fireEvent.change(within(dialog).getByPlaceholderText("Name this profile"), { target: { value: "Testing" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Create" }));

    await waitFor(() =>
      expect(m.createProfile).toHaveBeenCalledWith({ name: "Testing", gameVersion: "26.4.1", loader: "fabric" }),
    );
    // the profile is now the one the Play bar offers
    await waitFor(() => expect(screen.getByRole("button", { name: "Select active profile" })).toHaveTextContent("Testing"));
  });
});
