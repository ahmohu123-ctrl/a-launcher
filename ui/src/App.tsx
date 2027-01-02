import { useCallback, useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Background } from "./components/Background";
import { Logo } from "./components/Logo";
import { Wordmark } from "./components/Wordmark";
import { Sidebar } from "./components/Sidebar";
import { WindowControls } from "./components/WindowControls";
import { PlayerChip } from "./components/PlayerChip";
import { PlayBar } from "./components/PlayBar";
import { StatusLine, Tagline } from "./components/StatusLine";
import { Toast } from "./components/Toast";
import { Stage } from "./components/Stage";
import { Mods } from "./screens/Mods";
import { Profiles } from "./screens/Profiles";
import { Settings } from "./screens/Settings";
import type { Tab } from "./screens/tabs";
import { api, type Account, type Instance, type VersionInfo } from "./ipc/api";

const APP_VERSION = "0.1.0";

export default function App() {
  const [tab, setTab] = useState<Tab>("home");
  const [instances, setInstances] = useState<Instance[]>([]);
  const [active, setActive] = useState<Instance | null>(null);
  const [account, setAccount] = useState<Account | null>(null);
  const [versions, setVersions] = useState<VersionInfo[]>([]);
  const [toast, setToast] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [list, acc, vers, act] = await Promise.all([
          api.listInstances(),
          api.currentAccount(),
          api.listVersions(),
          api.activeInstance(),
        ]);
        if (!alive) return;
        setInstances(list);
        setActive(act ?? list[0] ?? null);
        setAccount(acc);
        setVersions(vers);
      } catch (e) {
        if (alive) setToast(e instanceof Error ? e.message : String(e));
      }
    })();
    return () => {
      alive = false;
    };
  }, []);

  const instance = active;

  const play = useCallback(async () => {
    if (busy) return;
    // A button that does nothing when pressed is a dead button. With no profile
    // there is nothing to launch, so say what is missing and open the page that
    // makes one instead of failing silently.
    if (!instance) {
      setToast("Create a profile first - the Create button on the Mods page makes one.");
      setTab("mods");
      return;
    }
    setBusy(true);
    const outcome = await api.launch(instance.id);
    setBusy(false);
    if (!outcome.ok) setToast(outcome.reason);
  }, [instance, busy]);

  const pickProfile = useCallback(async (id: string) => {
    const next = await api.setActiveInstance(id);
    setActive(next);
    setInstances((prev) => prev.map((i) => (i.id === next.id ? next : i)));
  }, []);

  const profileCreated = useCallback((p: Instance) => {
    setInstances((prev) => [...prev.filter((i) => i.id !== p.id), p]);
    setActive(p);
  }, []);

  const addAccount = useCallback(async (username: string) => {
    const acc = await api.createOfflineAccount(username);
    setAccount(acc);
  }, []);

  const status = !account
    ? { text: "No account yet", ready: false }
    : !instance
      ? { text: "No profile yet", ready: false }
      : { text: "Ready to play", ready: true };

  return (
    <Stage>
      <Background />

      <Logo />
      <Wordmark />

      <Sidebar active={tab} onSelect={setTab} />
      <WindowControls onAction={(a) => void api.windowControl(a)} />
      <PlayerChip account={account} onAddAccount={addAccount} />

      <AnimatePresence mode="wait">
        <motion.div
          key={tab}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.2, ease: [0.2, 0.8, 0.2, 1] }}
          className="absolute inset-0"
        >
          {tab === "mods" && (
            <Mods
              profile={instance}
              versions={versions}
              onProfileChange={profileCreated}
              onToast={setToast}
            />
          )}
          {tab === "profiles" && (
            <Profiles instances={instances} selectedId={instance?.id ?? null} onSelect={(id) => void pickProfile(id)} />
          )}
          {tab === "settings" && <Settings dataDir={null} version={APP_VERSION} />}
        </motion.div>
      </AnimatePresence>

      <PlayBar
        instance={instance}
        profiles={instances}
        onPlay={play}
        onPickProfile={(id) => void pickProfile(id)}
        onCreateProfile={() => setTab("mods")}
        busy={busy}
      />
      <StatusLine text={status.text} ready={status.ready} />
      <Tagline />
      <Toast message={toast} onDone={() => setToast(null)} />
    </Stage>
  );
}
