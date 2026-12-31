---
name: "Bold Modular UI"
description: "Dark-first, bold modular operational control center combining condensed neo-grotesque typography, soft neo-brutalist color blocking, and bento-inspired composition."
---

## Overview

Bold Modular UI creates interfaces that feel like a modern operational control center with a distinctive graphic identity: near-black canvas, layered charcoal surfaces, generously rounded bento feature modules, bold uppercase condensed headings, and purposeful color-blocked modules.

### Do's and Don'ts

- **Do** use a near-black canvas (`bg-canvas` `#070708`) with layered charcoal containers (`bg-base` `#171718`, `bg-surface` `#242425`, `bg-elevated` `#303031`).
- **Do** use one dominant accent per major color-blocked module (`accent-yellow`, `accent-mint`, `accent-periwinkle`, `accent-coral`, `accent-blue`) with high-contrast dark (`text-on-light` `#171718`) or off-white (`text-primary` `#FAFAF9`) foregrounds.
- **Do** use `Barlow Condensed` uppercase for display and section headings, and `Inter` for body and utility labels.
- **Do** vary corner radii by hierarchy: `rounded-xl` (24px) for major modules, `rounded-md` (14px) for nested panels, and `rounded-pill` (999px) for pills, filters, and primary actions.
- **Don't** outline every card with borders, use gradients, drop shadows, or glassmorphism.
- **Don't** rely on color alone to communicate status—always pair with clear text labels and icons.

## Colors

The palette pairs near-black and charcoal foundations with expressive flat graphic accents: signal red (`#ED3426`), coral (`#F5685B`), amber (`#EDA231`), warm yellow (`#F7CA65`), electric blue (`#2F32FE`), periwinkle (`#777AFF`), sage (`#8DA697`), mint (`#BBD2C5`), and teal (`#71A8A0`).

```yaml
colors:
  bg-canvas: "#070708"
  bg-base: "#171718"
  bg-surface: "#242425"
  bg-elevated: "#303031"
  bg-hover: "#3B3B3D"
  border-subtle: "#414143"
  text-primary: "#FAFAF9"
  text-secondary: "#B7B7B9"
  text-muted: "#858588"
  text-on-light: "#171718"
  accent-red: "#ED3426"
  accent-coral: "#F5685B"
  accent-amber: "#EDA231"
  accent-yellow: "#F7CA65"
  accent-blue: "#2F32FE"
  accent-periwinkle: "#777AFF"
  accent-sage: "#8DA697"
  accent-mint: "#BBD2C5"
  accent-teal: "#71A8A0"
  dark:
    primary: "#2F32FE"
    on-primary: "#FAFAF9"
    surface: "#171718"
    on-surface: "#FAFAF9"
    surface-variant: "#242425"
    on-surface-variant: "#B7B7B9"
    outline: "#414143"
```

## Typography

**Barlow Condensed** drives uppercase display and section headings; **Inter** handles body copy, utility labels, and metadata; **JetBrains Mono** renders paths, hashes, and identifiers.

Icons: Lucide

```yaml
typography:
  display-lg:
    fontFamily: "Barlow Condensed"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 34px
    letterSpacing: 0.4px
  hero-metric:
    fontFamily: "Barlow Condensed"
    fontSize: 36px
    fontWeight: 600
    lineHeight: 38px
    letterSpacing: -0.5px
  hero-metric-mobile:
    fontFamily: "Barlow Condensed"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 30px
    letterSpacing: -0.3px
  section-title:
    fontFamily: "Barlow Condensed"
    fontSize: 22px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: 0.3px
  secondary-metric:
    fontFamily: "Barlow Condensed"
    fontSize: 24px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: 0px
  card-heading:
    fontFamily: "Inter"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: -0.1px
  body-md:
    fontFamily: "Inter"
    fontSize: 15px
    fontWeight: 400
    lineHeight: 21px
    letterSpacing: 0px
  utility-label:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.2px
  meta-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
```

## Layout & Spacing

A 4px base spacing scale (`4, 8, 12, 16, 20, 24, 32, 40, 48`) structures desktop bento modules with `24px`–`32px` page padding, `16px`–`24px` grid gaps, and `20px`–`24px` card padding.

```yaml
spacing:
  space-1: 4px
  space-2: 8px
  space-3: 12px
  space-4: 16px
  space-5: 20px
  space-6: 24px
  space-8: 32px
  space-10: 40px
  space-12: 48px
```

## Elevation & Depth

Tonal surface hierarchy replaces drop shadows and borders: Level 0 near-black canvas (`#070708`), Level 1 charcoal primary containers (`#171718`), Level 2 lighter nested panels (`#242425`), Level 3 bold colored modules, and Level 4 pill/circular controls.

## Shapes

Large rounded rectangles for feature modules (`20px`–`24px`), medium rounded rectangles for nested panels (`14px`), and full pills (`999px`) for filters, segmented controls, and action buttons.

```yaml
rounded:
  xs: 6px
  sm: 10px
  md: 14px
  lg: 20px
  xl: 24px
  2xl: 30px
  pill: 999px
```

## Motion & Micro-interaction

Purposeful, crisp motion: `120ms` press feedback, `180ms` control transitions, `220ms` module expansion. No bouncing, continuous animation, or distracting glows.

```yaml
motion:
  press:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
  control:
    duration: 180ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
```

## Voice & Content Strategy

Direct, operational, and high-signal. Section titles use bold uppercase condensed typography; metrics use tabular figures; status indicators pair color with explicit text labels.
