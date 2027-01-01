/**
 * The player head, drawn from the classic 8x8 skin face: hair across the top and
 * sides, white eyes with a blue pupil, a beard strip along the jaw. Nearest
 * neighbour, no smoothing, so it reads as Minecraft rather than a cartoon face.
 */
const ROWS = [
  "hhhhhhhh",
  "hhhhhhhh",
  "hhsssshh",
  "hswsswsh",
  "hwbssbwh",
  "hssddssh",
  "hsmmmsh",
  "hddddddh",
];

const COLORS: Record<string, string> = {
  h: "#2b1f14",
  s: "#b58863",
  w: "#eef0ee",
  b: "#33455f",
  d: "#8a6746",
  m: "#5d4430",
};

export function SteveHead({ width = 62, height = 61 }: { width?: number; height?: number }) {
  return (
    <svg width={width} height={height} viewBox="0 0 8 8" preserveAspectRatio="none" shapeRendering="crispEdges" aria-hidden="true">
      {ROWS.flatMap((row, y) =>
        [...row].map((c, x) => (
          <rect key={`${x}-${y}`} x={x} y={y} width={1.02} height={1.02} fill={COLORS[c] ?? COLORS.s} />
        ))
      )}
    </svg>
  );
}
