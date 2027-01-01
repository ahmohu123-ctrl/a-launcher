import { L } from "../design/layout";

export function Wordmark() {
  return (
    <span
      className="absolute select-none font-normal uppercase text-[#b3b3bd]"
      style={{
        left: L.wordmark.left,
        top: 33,
        fontSize: L.wordmark.size,
        letterSpacing: L.wordmark.tracking,
        textShadow: "none",
      }}
    >
      A Launcher
    </span>
  );
}
