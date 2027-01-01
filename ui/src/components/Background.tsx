/** The environment layer. His own render, shipped as an asset, never a screenshot. */
export function Background() {
  return (
    <img
      src="./bg/launcher-bg.jpg"
      alt=""
      aria-hidden="true"
      draggable={false}
      className="pointer-events-none absolute inset-0 h-full w-full select-none object-cover"
    />
  );
}
