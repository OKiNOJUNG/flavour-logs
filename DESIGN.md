---
name: Flavour Logs
description: iOS Liquid Glass 60-30-10 operational design system for two-factory liquor flavour inventory, FEFO blending, and 90-day procurement tracking.
colors:
  cerulean-primary: "#036094"
  emerald-teal: "#0B7A75"
  daylight-mist: "#ECF6F8"
  daylight-deep: "#E0F1F6"
  glass-surface: "rgba(255, 255, 255, 0.78)"
  glass-strong: "rgba(255, 255, 255, 0.91)"
  rail-tint: "rgba(232, 247, 249, 0.84)"
  ink-primary: "#0F172A"
  ink-secondary: "#334155"
  ink-muted: "#475569"
  ink-on-accent: "#FFFFFF"
  sku-gr-teal: "#065F46"
  sku-ri-cobalt: "#0369A1"
  sku-ho-indigo: "#3730A3"
  sku-ma-copper: "#92400E"
  semantic-success: "#065F46"
  semantic-warning: "#92400E"
  semantic-danger: "#B91C1C"
  semantic-info: "#075985"
  dark-canvas: "#08151D"
  dark-glass: "rgba(13, 29, 41, 0.76)"
  dark-ink: "#F1F5F9"
typography:
  display:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Display, Noto Sans Thai, Segoe UI, sans-serif"
    fontSize: "2.35rem"
    fontWeight: 700
    lineHeight: 1.12
    letterSpacing: "-0.03em"
  headline:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Display, Noto Sans Thai, Segoe UI, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 700
    lineHeight: 1.3
    letterSpacing: "-0.02em"
  title:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Noto Sans Thai, Segoe UI, sans-serif"
    fontSize: "1.08rem"
    fontWeight: 700
    lineHeight: 1.35
    letterSpacing: "-0.015em"
  body:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Noto Sans Thai, Segoe UI, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.6
    letterSpacing: "normal"
  label:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Noto Sans Thai, Segoe UI, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 600
    lineHeight: 1.35
    letterSpacing: "normal"
  mono:
    fontFamily: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: "0.9rem"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "normal"
rounded:
  sm: "10px"
  md: "12px"
  lg: "16px"
  xl: "22px"
  pill: "9999px"
spacing:
  xs: "6px"
  sm: "12px"
  md: "18px"
  lg: "22px"
  xl: "28px"
components:
  button-primary:
    backgroundColor: "{colors.emerald-teal}"
    textColor: "{colors.ink-on-accent}"
    rounded: "{rounded.pill}"
    padding: "0 18px"
    height: "44px"
  button-primary-hover:
    backgroundColor: "{colors.cerulean-primary}"
    textColor: "{colors.ink-on-accent}"
    rounded: "{rounded.pill}"
    padding: "0 18px"
    height: "44px"
  button-glass:
    backgroundColor: "{colors.glass-strong}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.pill}"
    padding: "0 18px"
    height: "44px"
  glass-panel:
    backgroundColor: "{colors.glass-surface}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.xl}"
    padding: "22px"
  input-field:
    backgroundColor: "{colors.glass-strong}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.md}"
    padding: "10px 13px"
    height: "44px"
  badge-pill:
    backgroundColor: "{colors.rail-tint}"
    textColor: "{colors.sapphire-primary}"
    rounded: "{rounded.pill}"
    padding: "4px 11px"
---

# Design System: Flavour Logs

## Overview

**Creative North Star: "Daylight Liquid Glass Operations Bench"**

Flavour Logs adapts Apple iOS Liquid Glass materiality to an industrial liquor blending and 90-day procurement workspace shared between the Kratingdaeng and Kanchanasingkhon distilleries. Rather than defaulting to dim neon dashboards, it opens on a crisp daylight atmospheric canvas engineered for bright mixing-room and warehouse lighting, using frosted translucent planes, specular top hairlines, and deep high-contrast slate ink so critical batch numbers and FEFO stock levels remain effortless to scan.

The system strictly follows a 60-30-10 visual economy: 60% daylight atmospheric mist canvas, 30% frosted elevated glass surfaces and a subtly cobalt-tinted navigation rail, and 10% purposeful sapphire cobalt actions supported by analogous and complementary SKU identifiers. Every decorative AI trope—kicker eyebrows, gradient text, emoji icon substitutes, and nested ghost cards—is explicitly refused in favor of operational clarity and real numeric proof.

**Key Characteristics:**
- Daylight-first Liquid Glass materiality with full Dark Mode parity
- 60-30-10 color balance with WCAG AA (>= 4.5:1) verified text and badge contrast
- Thai-optimized generous leading (`1.6` body) and tabular numerals (`tabular-nums`) for all kg, drum, box, and liter readouts
- Purpose-matched feedback channels: Inline field errors, bottom-right `beUI` Toast stack, SweetAlert2 high-stakes confirmations, and Web Audio/Haptic multimodal cues

## Colors

The palette anchors calm daylight glass surfaces with a single primary cobalt accent and four distinct, color-quarantined Flavour SKU hues that maintain >= 4.5:1 contrast even inside tinted chips.

### Primary
- **Sapphire Primary** (`#1D4ED8`): Primary calls to action, active navigation pill, current Archify PO stage, Set A production bars, and keyboard focus rings.
- **Sapphire Hover** (`#1E40AF`): Hover and pressed feedback on primary buttons.

### Secondary (SKU Analogous & Complementary Identifiers)
- **GR Deep Emerald Teal** (`#0B5E56`): Identifies `GR-635743` stock bars, badges, and Set B comparison bars (analogous botanical tone).
- **RI Sapphire Cobalt** (`#1D4ED8`): Identifies `RI-369456` stock plates and batches.
- **HO Deep Royal Indigo** (`#4338CA`): Identifies `HO-819319` stock plates and retention sample chips (analogous step).
- **MA Burnished Copper Amber** (`#92400E`): Identifies `MA-329592` (the 1,000 kg / 3.15 kg SKU) and 90-day reorder urgency (complementary accent).

### Semantic
- **Forest Success** (`#065F46`): Completed Archify stages, delivered lots, QC passed, and balanced 1:1 Set A/B ratio.
- **Burnished Warning** (`#92400E`): Trigger-on-Delivery PO reorder alerts, near-expiry FEFO notices, and Kanchanaburi packaging return reminders.
- **Crimson Danger** (`#B91C1C`): Insufficient stock inline errors, persistent bell badge counter, and destructive confirmation actions.
- **Ocean Info** (`#075985`): Synthetic demo notice strip, PO timeline badges, and Firebase adapter readiness status.

### Neutral
- **Daylight Mist** (`#EEF3F8`) & **Daylight Deep** (`#E2EBF5`): 60% atmospheric backdrop behind subtle GPU-composited Aurora orbs.
- **Glass Surface** (`rgba(255, 255, 255, 0.74)`) & **Glass Strong** (`rgba(255, 255, 255, 0.88)`): 30% elevated Liquid Glass cards, popovers, inputs, and table containers.
- **Tinted Rail** (`rgba(235, 243, 252, 0.80)`): Left navigation rail separating persistent chrome from working content.
- **Deep Slate Ink** (`#0F172A`), **Secondary Ink** (`#334155`), **Muted Ink** (`#475569`): Primary, body, and metadata text on light glass; inverted to `#F1F5F9` / `#CBD5E1` / `#94A3B8` in dark mode (`#0B1220`).

### Named Rules
**The 60-30-10 Quarantine Rule.** High-saturation accent and SKU colors live exclusively inside action pills, progress fills, color swatches, and semantic badges—never flooding entire panels—keeping glass containers calm and scannable.

**The AA-on-Tint Rule.** Every text badge and status chip must preserve >= 4.5:1 contrast against its own tinted background in both Light and Dark Liquid Glass themes.

## Typography

**Primary UI Font:** `-apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Noto Sans Thai", "Segoe UI", sans-serif`
**Code / Identifier Font:** `"JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace`

**Character:** Native iOS system geometry paired with Noto Sans Thai produces clean, authoritative Thai diacritics and crisp operational density, while JetBrains Mono is reserved strictly for PO numbers, Lot/Batch IDs, and WASM diagnostics. All operational tables standardize Thai dates to `DD มิ.ย. YY` (e.g., `28 มิ.ย. 69`) with `tabular-nums` and strictly aligned `th.td-num`/`td.td-num` columns.

### Hierarchy
- **Display** (700, `2.35rem`, `1.12` line-height, `-0.03em` tracking): Bottleneck pair capacity headline metric only.
- **Headline** (700, `1.25rem`, `1.3` line-height, `-0.02em` tracking): Topbar view title.
- **Title** (700, `1.08rem`, `1.35` line-height, `-0.015em` tracking): Glass panel section headings.
- **Body** (400–500, `15px` / `0.9375rem`, `1.6` line-height): All operational prose, descriptions, and form inputs—extra leading prevents Thai vowel/tone-mark collisions.
- **Label** (600, `0.84rem`, `1.35` line-height): Form labels, table headers, and navigation items. Minimum functional text floor is `11.4px` (`0.76rem`).

### Named Rules
**The Tabular Measurement Rule.** Every weight (`kg`), drum count (`25 kg`), box count (`20 sets`), pair count, date, and liter volume uses `font-variant-numeric: tabular-nums` so numbers align vertically and never jitter during live WASM updates.

## Layout

Desktop (`> 860px`) renders a sticky `274px` tinted glass sidebar rail paired with a fluid workspace (`max-width: 1380px`, `22px 24px` padding, `20px` vertical rhythm). The Dashboard uses an asymmetric command grid (`1.55fr / 1fr`) rather than uniform card grids, placing the 6-stage Archify PO-to-Delivery pipeline at the top followed by live bottleneck stock plates and Side A/B balance.

Below `1120px`, multi-column forms, calendars, and command panels stack cleanly to single-column, and the Archify pipeline refolds from 6 columns to 3 columns. Below `860px`, the sidebar collapses into a 5-slot floating Bottom Glass Dock (`48px` tap targets) with a slide-up More Sheet providing 1-tap access to all 8 operational views, while calendar cells switch from labeled chips to color-coded status dots for zero horizontal overflow at `390px`.

## Elevation & Depth

Depth is expressed through layered Liquid Glass translucency (`backdrop-filter: blur(20px) saturate(165%)`) combined with a crisp top specular rim (`inset 0 1px 0 rgba(255, 255, 255, 0.92)`) and soft downward ambient shadow. Inner grouping surfaces (`surface-well`) step recessed into subtle flat tint without stacking nested drop shadows.

### Shadow Vocabulary
- **Glass Panel Elevation** (`box-shadow: 0 12px 32px -14px rgba(15, 31, 56, 0.14), 0 2px 6px -2px rgba(15, 31, 56, 0.06)`): Resting primary cards and workspace panels.
- **Popover / Floating Chrome** (`box-shadow: 0 22px 48px -14px rgba(15, 31, 56, 0.22), 0 4px 12px -2px rgba(15, 31, 56, 0.08)`): Notification Drawer, Toast Stack, SweetAlert2 modals, and Mobile Bottom Glass Dock.

### Named Rules
**The Single-Elevation Rule.** Never nest elevated glass cards inside elevated glass cards; inner subdivisions use hairline borders or flat recessed wells.

## Shapes

Every surface follows soft continuous iOS corner geometry: large glass panels use `22px` radius, inner wells and stage nodes use `16px`, form controls use `12px`, and buttons, badges, Dynamic Island, and toast pills use full capsule rounding (`9999px`). Icons are exclusively authored inline SVG (`1.8px–2px` stroke) with active weight shift and subtle spring hover scale.

## Components

### Buttons
- **Shape:** Full capsule (`9999px`), minimum `44px` touch target (`36px` compact secondary actions in dense tables).
- **Primary:** Sapphire Primary (`#1D4ED8`) with white ink, top inner specular highlight, subtle lift (`translateY(-1px)`) on hover, and tactile press (`scale(0.97)`).
- **Glass Secondary:** Strong frosted glass (`rgba(255, 255, 255, 0.88)`) with hairline stroke; shifts border and text to Sapphire on hover.

### Glass Panels & Spotlight Cards
- **Corner Style:** `22px` rounded glass container with `22px` internal padding (`14px` on mobile).
- **Interaction:** Desktop pointer-tracked radial light sheen (`requestAnimationFrame`-throttled, disabled on coarse touch pointers).

### Inputs & Inline Errors
- **Style:** `44px` height, `12px` radius, `1.5px` stroke on strong frosted surface.
- **Focus / Error:** Focus renders a `3.5px` sapphire ring; invalid state switches to Crimson Danger stroke + inline recovery guidance directly below the field.

### Navigation & Dynamic Island
- **Desktop Rail:** `274px` frosted tinted rail with pill counts (`white-space: nowrap`) and active frosted card state.
- **Dynamic Island Pill:** Centered topbar live operational pill pulsing on stock/PO state mutations and opening the Notification Drawer when alerts exist.
- **Mobile Bottom Dock + More Sheet:** 5-tab floating glass dock with slide-up sheet exposing Packaging, Samples, Reports, Settings, and Archify Diagram.

### Persistent Notification Bell & Drawer
- **Behavior:** Red numeric badge persists across views and reloads even after inspecting details until the operator explicitly clicks Clear and confirms via SweetAlert2.

### Flow Path PO-to-Delivery Pipeline & Process Tracking Timeline Modal (v2.5)
- **Pipeline Strip:** 6 interactive stage cards wired to `ARCHIFY_PROCUREMENT_IR`, showing completed checkmarks, active accent highlight, elapsed/remaining days out of 90-day lead time, direct "ดูไทม์ไลน์ติดตามสถานะ" trigger, and 1-click stage advancement.
- **Process Tracking Timeline Modal:** Split-panel courier-style tracker rendered strictly in Flavour Logs Liquid Glass tokens (Light & Dark parity): left summary column shows Lot/PO metadata (with inline `+ ใส่เลข PO`), per-Flavour Batch + MFG/EXP wells, and quick actions (edit & delete available to both `staff` and `admin`); right vertical timeline traces Stage 1 → 6 with date/time stamps (`28 มิ.ย. 69 · 09:23`), circular SVG icons (`done` / `current` / `upcoming`), and live operational details.

### Dynamic Flavour Palette & Responsive Mobile PO Memo (v2.7)
- **8-Hue Quarantined Flavour Palette:** Admin-managed Flavours choose from 8 WCAG AA light/dark token pairs (`emerald`, `cerulean`, `indigo`, `copper`, `teal`, `plum`, `rose`, `slate`) used consistently across badges, progress bars, and bottle labels.
- **Mobile PO Memo (A4) & Signature:** Uses a mobile tab switcher (`แก้ไขข้อมูล & รายการ` / `ตัวอย่างเอกสาร A4`), a touch-scrollable horizontal viewport (`overflow-x: auto`, `touch-action: pan-x pan-y`) plus a fit-to-screen toggle, embedded crisp blue-ink handwritten signature above `( นางสาวพัชรี นิปัทธหัตถพงศ์ )` (`print-color-adjust: exact`), and compact responsive item cards with Admin Flavour dropdown + custom `อื่นๆ` entry.

## Do's and Don'ts

### Do:
- **Do** keep all functional text at or above `11.4px` (`0.76rem`) and Thai body copy at `1.6` line-height.
- **Do** use `tabular-nums` on every numeric KPI, weight, drum, box, and table cell.
- **Do** route notifications through bottom-right Toast Stack (non-blocking), Inline hints (validation), and SweetAlert2 (stock-mutating/alert-clearing confirmations).
- **Do** preserve `>= 44px` tap targets on primary navigation and topbar controls across desktop and mobile.

### Don't:
- **Don't** add eyebrow/kicker labels above headings, gradient text fills, or emoji in place of authored SVG icons.
- **Don't** clear the Bell Badge automatically on open; clearing must always remain an explicit user decision.
- **Don't** place containers without inset padding around bordered tables or flush text against visible edges.
- **Don't** allow decorative animations to run without honoring `prefers-reduced-motion`.
