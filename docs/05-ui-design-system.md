# 5. UI design system

Status: structure fixed, visual direction **held** until Ahmed sends his reference
photo. His rule is that a reference gets copied, not interpreted, so nothing visual
is being invented ahead of it. What follows is the system the reference will be poured
into.

## Structure

- One shell: title bar (our own window buttons), a single navigation column, content
  area, one status line. No nested card-in-card layouts.
- Screens: Home, Versions, Profiles, Mods, Screenshots & saves, Installations,
  Account, Settings, plus the download/install progress surface.
- Every screen uses the same primitives: `Panel`, `Row`, `Field`, `Slider`, `Toggle`,
  `Select`, `Button`, `Progress`, `EmptyState`, `Toast`. No screen draws its own
  one-off control.

## Tokens (single source: `ui/src/design/tokens.ts` -> CSS variables)

- Spacing scale: 4 / 8 / 12 / 16 / 24 / 32 / 48. Only these.
- Radii: 6 / 10 / 14. Only these.
- Type: one family, five sizes (12/13/14/16/20) plus one display size. Two weights.
- Colour: background, surface, surface-raised, border, text, text-muted, accent,
  accent-soft, danger, success. No raw hex outside tokens.
- Depth: one shadow token, one border token. No glow, no gradient stacks.

## Motion language

- Durations: 120 ms (state change), 200 ms (enter/leave), 320 ms (screen change).
- Easing: one curve for entrances (`cubic-bezier(.2,.8,.2,1)`), one for exits.
- Every animation must do one of: show where something came from, show what changed,
  or cover a wait that is actually happening. Nothing loops for decoration.
- No animated background on the app shell. A moving background costs GPU on an
  Intel HD 4000 for zero information.
- Reduced motion: `prefers-reduced-motion` and an in-app switch collapse durations to
  0 ms and disable transforms, keeping opacity changes only.
- GPU budget, measured not assumed: no `backdrop-filter` on scrolling content, no
  box-shadow animation, transforms and opacity only, `will-change` never permanent.

## Performance budget (hard)

- Cold start to first painted screen: target under 1.5 s on his laptop.
- Idle UI cost: no animation running when nothing changes; no polling timers.
- Bundle: React + our code only, no icon pack (inline SVG), fonts subset locally.
- Any screen that renders more than ~200 rows virtualises.

## What he sees first

Frames of real screens rendered from the real components, inspected at full size
before they are sent. Not mockups in another tool.
