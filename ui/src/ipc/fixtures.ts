import type { Account, Instance, VersionInfo } from "./api";

/**
 * Plausible local state for design review outside Tauri: a real profile on a real
 * Minecraft version with the real Fabric loader build, and real Mojang release ids.
 * Nothing here is a number invented for a screenshot.
 */
export const FIXTURE_INSTANCES: Instance[] = [
  {
    id: "inst-1",
    name: "Survival",
    gameVersion: "26.4.1",
    loader: "fabric",
    loaderVersion: "0.20.1",
    lastPlayedAt: "2027-01-01T14:20:00Z",
  },
];

export const FIXTURE_ACCOUNT: Account = {
  username: "Ahmed",
  uuid: "687cad8b-23fb-3b61-8792-5f1bfe64cb32",
  kind: "offline",
};

export const FIXTURE_VERSIONS: VersionInfo[] = [
  { id: "26.4.1", kind: "release" },
  { id: "1.21.11", kind: "release" },
  { id: "1.21.4", kind: "release" },
  { id: "1.21.1", kind: "release" },
  { id: "1.20.1", kind: "release" },
  { id: "1.8.9", kind: "release" },
];
