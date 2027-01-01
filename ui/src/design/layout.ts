/**
 * Positions measured from the master reference image (39127, 1672x941) and
 * scaled by 1440/1672 = 0.861244 into the app's design coordinate space
 * (1440x810). Every number here is a measurement, not an estimate: change one
 * only after measuring the reference again.
 */
export const STAGE = { width: 1440, height: 810 } as const;

export const L = {
  /** Sidebar panel: x 0..99, y 215..941 in the reference. */
  sidebar: { left: 8, top: 150, width: 78, height: 660, radius: 10 },
  /** Nav icons: 28px boxes, centres at y 263.5 / 341 / 418.5 / 495, x 55. */
  nav: { x: 47.4, size: 26, centers: [226.9, 293.7, 360.5, 426.3] as const, gap: 66.6 },
  /** Lime active indicator: x 0..6, y 232..298. */
  activeBar: { width: 5, height: 57, radius: 3 },
  /** Logo mark: x 51..103, y 31..74. */
  logo: { left: 37.55, top: 21.9, width: 55.9, height: 47.2 },
  /** Wordmark: cap height 14px at x 136..322. */
  wordmark: { left: 117, size: 17, tracking: "0.37em" },
  /** Window controls: glyph centres y 35, x 1502 / 1563 / 1625. */
  controls: { y: 35, minimizeX: 1293.5, maximizeX: 1346, closeX: 1399.5, hit: 34 },
  /** Player avatar: 50px circle centred at 1565,100. */
  avatar: { cx: 1345.5, cy: 92, ring: 45, headW: 29, headH: 26 },
  chevron: { cx: 1399.5, cy: 87 },
  /** Play button: x 629..972, y 750..850. */
  play: { left: 542, top: 646, width: 295, height: 86, radius: 14 },
  /** Version chip: x 992..1147, same band. */
  chip: { left: 854, top: 646, width: 134, height: 86, radius: 14 },
  playIcon: { cx: 653.6, cy: 689, width: 26, height: 26 },
  playText: { left: 685, size: 26 },
  versionText: { left: 872, size: 19 },
  chipChevron: { cx: 959, cy: 689 },
  /** Status: lime dot centred at 138,854 (9px), text from x 165, 17px. */
  status: { dotCx: 118.9, dotCy: 735.5, dotSize: 8, textLeft: 142, size: 15 },
  /** Tagline: right-aligned, ends at x 1600, 17px. */
  tagline: { right: 27, y: 729, size: 19 },
} as const;
