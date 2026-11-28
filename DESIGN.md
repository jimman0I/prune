---
name: Prune
description: A disk cleaner that shows what uses the space, set as Aurora Deck, obsidian ground, one cyan for what you click, mono for what was measured.
colors:
  obsidian: "#09090b"
  panel: "#131316"
  ink: "#fafafa"
  ink-2: "#a1a1aa"
  ink-3: "#85858f"
  cyan: "#18a9c2"
  cyan-hover: "#2bbdd6"
  cyan-deep: "#148b9f"
  cyan-ink: "#09090b"
  bar-programs: "#d4d4d8"
  bar-else: "#71717a"
  danger: "#ec5162"
  danger-ink: "#f7a8b0"
  warning: "#f59e0b"
  success: "#5db872"
  daylight-ground: "#f7f6f4"
  daylight-ink: "#1c1917"
  daylight-cyan: "#11728d"
typography:
  display:
    fontFamily: "Geist, Segoe UI, system-ui, sans-serif"
    fontSize: "clamp(36px, 4.4vw, 56px)"
    fontWeight: 600
    lineHeight: 1.06
    letterSpacing: "-0.03em"
  headline:
    fontFamily: "Geist, Segoe UI, system-ui, sans-serif"
    fontSize: "clamp(28px, 3vw, 36px)"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Geist, Segoe UI, system-ui, sans-serif"
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.01em"
  body:
    fontFamily: "Geist, Segoe UI, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Geist, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    letterSpacing: "0.14em"
  figure-hero:
    fontFamily: "JetBrains Mono, Consolas, monospace"
    fontSize: "clamp(64px, 13.5vw, 190px)"
    fontWeight: 500
    lineHeight: 0.9
    letterSpacing: "-0.04em"
    fontFeature: "tabular-nums"
  figure-row:
    fontFamily: "JetBrains Mono, Consolas, monospace"
    fontSize: "clamp(48px, 6vw, 84px)"
    fontWeight: 500
    lineHeight: 0.95
    letterSpacing: "-0.035em"
    fontFeature: "tabular-nums"
  data:
    fontFamily: "JetBrains Mono, Consolas, monospace"
    fontSize: "12px"
    fontWeight: 400
    letterSpacing: "0"
    fontFeature: "tabular-nums"
rounded:
  xs: "4px"
  sm: "8px"
  md: "10px"
  lg: "12px"
  xl: "14px"
  card: "16px"
  pill: "9999px"
spacing:
  gutter: "24px"
  gap-row: "56px"
  row-pad: "44px"
  section: "128px"
components:
  button-primary:
    backgroundColor: "{colors.cyan}"
    textColor: "{colors.cyan-ink}"
    rounded: "{rounded.md}"
    padding: "14px 22px"
  button-primary-hover:
    backgroundColor: "{colors.cyan-hover}"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    padding: "8px 16px"
  glass-frame:
    backgroundColor: "{colors.panel}"
    rounded: "{rounded.xl}"
---

# Design System: Prune

## Overview

**Creative North Star: "Aurora Deck"**

One world, two surfaces. The desktop app and the website share an obsidian ground (#09090b) lit by faint teal washes, a single cyan that means "you can click this", Geist for words and JetBrains Mono for anything measured. Depth comes from hairline rules and glass, never from colour. The tool is opened when something is wrong with a drive, so the system stays quiet, legible and honest: a figure is a figure, a button is a button, nothing performs.

The app is Operate mode: dense, 11-12px tabular text, dashboard widgets in glass panels, a dark theme plus a measured light "daylight" theme. The website is Persuade mode (landing) and Read mode (guides). Same tokens, different scale: the landing page is a datasheet where true figures are set enormous in mono (up to 190px) with one plain sentence each, separated by hairline rules instead of cards. Guides drop to a 720px reading column at 17px body.

**Key Characteristics:**
- Obsidian ground with cyan-only washes (no second or third hue in the backdrop).
- One action colour, cyan; status colours are separate hues and never cyan.
- Geist 600 with tight tracking for headings; mono with tabular numerals for every measured value.
- Hairline rules (white at 8%) divide content; glass frames hold screens and panels.
- Motion is state feedback; the site has one load reveal; reduced motion is respected everywhere.

## Colors

A near-black neutral field with one cool accent and a separate, small status family.

### Primary
- **Action Cyan** (#18a9c2): the colour of things you click or select: the Download button, primary buttons, links' underline, focus ring, checked boxes. 7.10:1 on the ground. Hover steps to Lifted Cyan (#2bbdd6); the app's button gradient bottoms out at Deep Cyan (#148b9f).
- **Cyan Ink** (#09090b): the label on any filled cyan control. White on this cyan is 2.4-2.8:1, so ink is always obsidian.

### Neutral
- **Obsidian** (#09090b): page ground.
- **Panel** (#131316): opaque panels, code blocks, screen frames, select popups.
- **Ink** (#fafafa): primary text. **Ink Two** (#a1a1aa): secondary text, captions, units. **Ink Three** (#85858f): placeholders, column headers, footnotes; measured 5.45:1 on the ground and the floor for this tier.
- **Hairline** (white 8% site, 6% app) and **Strong Hairline** (white 16%): rules and frame edges. **Control Edge** (white 36%) in the app for boundaries that must be found (unticked box, off switch).
- **Drive Bar greys** (#d4d4d8 programs, #71717a everything else): the stacked space bar is neutral on purpose; free space is the empty, outlined remainder.

### Status (app only)
- **Danger** (#ec5162, ink #f7a8b0), **Warning** (#f59e0b), **Success** (#5db872): readouts, badges, destructive buttons. Running or enabled is green, never cyan. Categorical purple (#8b5cf6) and blue (#3b82f6) are data-viz only.

### Daylight theme (app only)
Warm off-white ground (#f7f6f4), warm near-black ink (#1c1917), accent darkened to #11728d so white text reads 5.5:1 on it. Not an inversion: every value is re-measured. The website ships dark only.

### Named Rules
**The One Click Colour Rule.** Cyan marks what can be acted on and nothing else. A state, a category or a decoration never uses it, so it can never be confused with the thing you press. On the site it is the Download button, link underlines and the focus ring.

**The Washes Are Cyan Rule.** The backdrop is the accent at 10-16% in radial pools (top-left, top-right, bottom-right; the site adds a fourth at bottom-left). Never add a violet or blue wash beside it.

**The Measured Contrast Rule.** Text tokens are chosen by measured ratio against every ground they sit on, not by taste. A new tier or theme value ships with its number.

## Typography

**Display and Body Font:** Geist (Segoe UI, system-ui fallback), weights 400, 500, 600, bundled with the app and the site; no network font fetch.
**Data Font:** JetBrains Mono (Consolas fallback), weights 400, 500, tabular numerals.

**Character:** A neutral technical grotesque for sentences, a mono for facts. One family carries heading and body; hierarchy comes from weight 600 and tightened tracking, not from a second typeface.

### Hierarchy
- **Display** (600, clamp 36-56px, 1.06, -0.03em): site hero headline only.
- **Headline** (600, clamp 28-36px, -0.02em): site section titles; closer clamps up to 44px.
- **Title** (600, 22px, 1.3): spec-row statements; guides use 25px h2 and 19px h3.
- **Body** (400, 17px, 1.6): site prose, capped near 60ch (lede 34ch); guide reading column 720px. The app body is 11-12px, letter-spacing -0.006em.
- **Label** (600, 13px, +0.14em, brand wordmark only): the one tracked-out label, in the top bar next to the logo.
- **Figure** (mono 500, tabular, tight negative tracking): hero figure up to 190px at line-height 0.9; spec-row figures 48-84px; the unit beside a figure drops to 0.38-0.42em in Ink Two.
- **Data** (mono, 12-15px): paths, commands, table first columns, drive legend values, code in guides.

### Named Rules
**The Mono Means Measured Rule.** Anything counted, sized or typed as a command is JetBrains Mono with tabular numerals. Words are never mono.

**The Unit Steps Down Rule.** A unit (GB, %, ms) sits beside its figure at about 40% of the size in the secondary ink.

## Layout

App: a padded shell (24px) with a nav rail and glass dashboard widgets, dense tables and a treemap; operates at 11-12px. Site: a 1180px container with 24px gutters; the hero is a 5fr/7fr grid (words left, figure right, aligned to the baseline end); the spec sheet is rows of 5fr figure / 7fr plain words with a 56px gap, 44px vertical padding and hairlines between, and screens spanning the full row beneath. Sections are separated by 128px (96px on mobile). Below 860px everything stacks, the figure left-aligns, and screenshots keep a 720px minimum width and scroll sideways rather than shrinking unreadable.

### Named Rules
**The Rule, Not the Card Rule.** Facts are separated by hairline rules and whitespace. Feature-card grids and gradient heroes are not part of this world.

**The Scale Follows Mode Rule.** Persuade (landing) may set figures at 48-190px; Read (guides) stays at 720px and 17-19px; Operate (the app) stays dense at 11-12px. A figure never grows in the app, and a table never shrinks on the site.

## Elevation & Depth

Hybrid, restrained. Surfaces are flat at rest; depth is a hairline ring plus, for elevated frames, a large soft black shadow. The app's glass is a 60%-obsidian panel with a 24px blur and 180% saturation over the washes, which is why the washes must stay visible. In the light theme the shadows are two-layer and the washes drop to about a third.

### Shadow Vocabulary
- **Hairline ring** (`0 0 0 1px rgba(255,255,255,0.16)`): edge of frames, drive bar, notes.
- **Frame lift** (`0 24px 64px -16px rgba(0,0,0,0.7)`): site screenshot frames.
- **Panel** (`0 8px 32px rgba(0,0,0,0.2)`) and **Raised** (`0 12px 36px rgba(0,0,0,0.28)`): app glass panels and tooltips.
- **Button edge** (`inset 0 1px 0 rgba(255,255,255,0.25), 0 2px 6px rgba(0,0,0,0.35)`): app primary button; ordinary black, no coloured glow.

### Named Rules
**The Glass Needs Something Behind It Rule.** Blur only reads over real colour variation. Keep the washes at their current opacities; when transparency is reduced, glass falls back to the opaque Panel colour and the washes go.

## Shapes

Soft, consistent rounding: 4px focus ring and checkbox, 8px small controls, 10-12px buttons, notes and ghost buttons, 14px site screen frames, 16px app cards, 9999px for the app's primary and danger pills and the drive bar. The site's single filled button is a 10px rounded rectangle rather than the app's pill; both are accepted, each within its surface.

## Components

### Buttons
- **Primary:** cyan fill with obsidian ink, weight 600. App: pill, vertical gradient from cyan to deep cyan, inset top highlight, 8px 20px padding, 1px lift on hover. Site Download: flat cyan, 10px radius, 14px 22px padding, hover to lifted cyan, 1px press. It is the only filled control on the site.
- **Ghost:** transparent, 1px subtle border, 12px radius; hover adds a 5% white wash and a stronger border; press scales to 0.98.
- **Danger and Remove:** tinted red pill with lighter red ink; the per-row Uninstall is neutral outlined until aimed at, then turns danger.
- **Focus:** 2px cyan outline, 2px offset (3px on the site), 4px radius, `:focus-visible` only; pill and glass controls keep the ring on their own shape.

### Glass Frames
Screenshots and dashboard panels sit in a rounded frame: Panel ground, hairline ring, frame lift, caption row in Ink Three under a hairline. App glass adds blur; site frames use a solid Panel so the real screenshot stays accurate.

### Drive Bar
A 10px pill, outlined with the strong hairline, stacked of programs (light grey), everything else (mid grey) and the empty remainder as free; legend beneath in Ink Two with mono values. The same three parts on the site and in the dashboard.

### Spec Row
Figure left (mono, 48-84px, with small unit), statement and one or two sentences right (22px 600 title, Ink Two body, 60ch), hairline above, optional screen below.

### Inputs and Selection
Checkboxes are one component: 15px, 4px radius, Control Edge border, checked fills cyan with an obsidian tick. Selection highlight is cyan at 35%. Links on the site are Ink with a cyan 1px underline that brightens on hover; the guide list titles shift to lifted cyan on hover.

### Navigation
Site: 64px top bar, hairline below, wordmark in 13px tracked caps with the logo, secondary-ink links brightening to Ink. App: nav rail with a sliding active indicator.

### Motion
Easing is ease-out-expo, `cubic-bezier(0.16, 1, 0.3, 1)`, no overshoot. Site: exactly one reveal, the drive bar wiping in left to right over 1400ms as one piece, only when motion is allowed. App: 240ms screen-in (6px rise), 120-160ms press and hover feedback, slow ambient aurora drift (34s and 47s, transform only, paused when the window is inactive). Reduced motion collapses animation and transition to about 1ms and removes hover lifts; low power mode and reduced transparency do the same plus drop glass blur.

## Do's and Don'ts

### Do:
- **Do** use cyan (#18a9c2) only for actions, links, selection and focus.
- **Do** set every figure in JetBrains Mono with tabular numerals, with a small unit in Ink Two.
- **Do** separate content with 8% white hairlines and generous whitespace.
- **Do** put screenshots in the hairline-and-shadow frame, on real captures with provenance.
- **Do** measure text contrast against its actual ground; Ink Three is the lowest tier allowed for text.
- **Do** honour `prefers-reduced-motion`, reduced transparency and forced colours on every new surface.

### Don't:
- **Don't** add a second accent, or use cyan for status; running and enabled are green.
- **Don't** use a violet or blue wash beside the cyan ones, or a coloured outer glow on controls.
- **Don't** build feature-card grids or gradient heroes; use spec rows.
- **Don't** use emoji or hover-only text; the app also strips native title tooltips.
- **Don't** bounce or overshoot; this tool deletes things.
- **Don't** fetch fonts or assets from the network; Geist and JetBrains Mono ship bundled.
