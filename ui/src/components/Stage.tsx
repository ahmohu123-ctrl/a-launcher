import { useEffect, useState, type ReactNode } from "react";
import { STAGE } from "../design/layout";

/**
 * Fixed 1440x810 design space, scaled to the window. Keeps the reference's
 * proportions at any window size instead of reflowing into a different layout.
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
    <div className="fixed inset-0 grid place-items-center bg-[#05060a]">
      <div
        className="relative overflow-hidden"
        style={{ width: STAGE.width, height: STAGE.height, transform: `scale(${scale})` }}
      >
        {children}
      </div>
    </div>
  );
}
