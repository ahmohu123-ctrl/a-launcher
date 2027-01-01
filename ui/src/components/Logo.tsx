import { L } from "../design/layout";

/**
 * His own mark, ordinary alpha compositing, no blend mode. `screen` was tried and
 * rejected: it pulls the purple scene into the mark and turns his green cyan. The
 * asset carries its own graded alpha, so plain alpha is enough.
 * Shape, gradient and glow are his; nothing here traces or recolours it.
 */
export function Logo() {
  return (
    <img
      src="./brand/logo-a-ui.png"
      alt="A Launcher"
      draggable={false}
      className="pointer-events-none absolute select-none"
      style={{
        left: L.logo.left,
        top: L.logo.top,
        width: L.logo.width,
        height: L.logo.height,
        objectFit: "contain",
      }}
    />
  );
}
