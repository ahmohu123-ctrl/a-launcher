import { motion } from "framer-motion";
import { L } from "../design/layout";
import { HomeIcon, ModsIcon, ProfilesIcon, SettingsIcon } from "./icons";
import type { Tab } from "../screens/tabs";

const items: { id: Tab; label: string; Icon: typeof HomeIcon }[] = [
  { id: "home", label: "Home", Icon: HomeIcon },
  { id: "mods", label: "Mods", Icon: ModsIcon },
  { id: "profiles", label: "Profiles", Icon: ProfilesIcon },
  { id: "settings", label: "Settings", Icon: SettingsIcon },
];

export function Sidebar({ active, onSelect }: { active: Tab; onSelect: (t: Tab) => void }) {
  return (
    <nav
      className="absolute border border-[color:var(--border)]"
      style={{
        left: L.sidebar.left,
        top: L.sidebar.top,
        width: L.sidebar.width,
        height: L.sidebar.height,
        background: "rgba(78,82,96,0.26)",
        borderRadius: L.sidebar.radius,
      }}
      aria-label="Main"
    >
      {items.map(({ id, label, Icon }, index) => {
        const isActive = active === id;
        const top = L.nav.centers[index] - L.nav.size / 2 - L.sidebar.top;
        return (
          <button
            key={id}
            type="button"
            onClick={() => onSelect(id)}
            aria-label={label}
            aria-current={isActive ? "page" : undefined}
            title={label}
            className="group absolute grid place-items-center rounded-md transition-colors duration-150 hover:text-white focus-visible:outline-none"
            style={{ left: L.nav.x - L.nav.size / 2, top, width: L.nav.size, height: L.nav.size }}
          >
            <Icon size={L.nav.size} className={isActive ? "text-white" : "text-[#6d7380] group-hover:text-[#c9ccd4]"} />
            {isActive && (
              <motion.span
                layoutId="nav-active"
                transition={{ duration: 0.2, ease: [0.2, 0.8, 0.2, 1] }}
                className="pointer-events-none absolute bg-[color:var(--accent)]"
                style={{
                  // Flush with the window edge, outside the panel, as in the reference.
                  left: -(L.sidebar.left + L.nav.x - L.nav.size / 2),
                  top: (L.nav.size - L.activeBar.height) / 2,
                  width: L.activeBar.width,
                  height: L.activeBar.height,
                  borderRadius: `0 ${L.activeBar.radius}px ${L.activeBar.radius}px 0`,
                }}
              />
            )}
          </button>
        );
      })}
    </nav>
  );
}
