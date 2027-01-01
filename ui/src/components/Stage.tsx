import { useEffect, useState, type ReactNode } from "react";
import { STAGE } from "../design/layout";

/**
 * Fixed 1440x810 design space, scaled to the window. Keeps the reference's
 * proportions at any window size instead of reflowing into a different layout.
 *
 * The scaled box is wrapped in a layout box of the scaled size and the transform
 * origin is the top-left corner: with a plain `transform: scale()` the element keeps
 * its 1440px layout width, so on a 1280px-wide screen it centred itself off the right
 * edge and clipped the last card column.
 */
export function Stage({ children }: { children: ReactNode }) {
  const [scale, setScale] = useState(1);
  useEffect(() => {
    const fit = () => setScale(Math.min(window.innerWidth / STAGE.width, window.innerHeight / STAGE.height));
    fit();
    window.addEventListener("resize", fit);
    return () => window.removeEventListener("resize", fit);
  }, []);
  return (
    <div className="fixed inset-0 grid place-items-center overflow-hidden bg-[#05060a]">
      <div style={{ width: STAGE.width * scale, height: STAGE.height * scale }}>
        <div
          className="relative overflow-hidden"
          style={{
            width: STAGE.width,
            height: STAGE.height,
            transform: `scale(${scale})`,
            transformOrigin: "top left",
          }}
        >
          {children}
        </div>
      </div>
    </div>
  );
}
