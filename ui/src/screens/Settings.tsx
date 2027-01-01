import { Panel, Row } from "./Panel";

export function Settings({ dataDir, version }: { dataDir: string | null; version: string }) {
  return (
    <Panel title="Settings" subtitle="What the launcher is actually using.">
      <Row label="Launcher version" value={version} />
      <Row label="Data directory" value={dataDir ?? "browser preview"} />
      <Row label="Memory profile" value="Balanced · 4096 MB" />
      <Row label="Language" value="English" />
    </Panel>
  );
}
