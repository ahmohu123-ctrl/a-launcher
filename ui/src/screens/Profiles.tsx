import { Panel, Row } from "./Panel";
import type { Instance } from "../ipc/api";

export function Profiles({
  instances,
  selectedId,
  onSelect,
}: {
  instances: Instance[];
  selectedId: string | null;
  onSelect: (id: string) => void;
}) {
  return (
    <Panel title="Profiles" subtitle="One profile per way you play.">
      {instances.length === 0 && <p className="text-[13px] text-[color:var(--text-dim)]">No profiles yet.</p>}
      {instances.map((i) => (
        <Row
          key={i.id}
          label={i.name}
          value={`${i.gameVersion} · ${i.loader}`}
          action={
            <button
              type="button"
              onClick={() => onSelect(i.id)}
              className="rounded-md border border-white/15 px-2 py-1 text-[12px] text-muted transition-colors hover:border-white/30 hover:text-white"
            >
              {selectedId === i.id ? "Selected" : "Use"}
            </button>
          }
        />
      ))}
    </Panel>
  );
}
