# Brand: alpukatmentega logo

Specification for the logo assets in `assets/`. The design follows the shared ecosystem DNA in
the `manifesting-my-logo` pack: a minimal, technical, wordmark-led logo with a single dot above
the name. No deviation from the DNA values below was requested or taken.

## DNA values used

| Item | Value |
| --- | --- |
| Canvas (wordmark and lockup) | `viewBox="0 0 520 200"` |
| Accent dot | `cx="260.00"`, `cy="47.75"`, `r="4.5"` |
| Dot color choice | `#7FA6C9` on light files (the pack allows `#7FA6C9` or `#7B93E8`; this package uses `#7FA6C9`) |
| Foreground (light files) | `#1F2A44` |
| Foreground (dark files) | `#EEF2F8`, dot `#8FB7D8` |
| App icon tile | `#1F2A44` rounded square, letter `#F8FAFC`, dot `#8FB7D8` |

## Construction

- Wordmark: `alpukatmentega` in lowercase, centered in the 520x200 canvas, baseline at `y=136`.
  The dot sits alone above the middle of the name at `(260, 47.75)` and is the only accent.
- Mark: a lowercase `a` in a 128x128 canvas, baseline at `y=93`, centered, with the same dot
  above it at `(64, 33.47)`. The mark is the simple secondary form of the wordmark: first letter
  plus dot.
- Type is converted to letter outlines, so every SVG is self-contained and renders without a
  font installed. The outlines were generated from DejaVu Sans Bold; the files carry no font
  dependency and no external reference.
- Clear space: keep at least 24 canvas units free on every side of the wordmark and lockup, and
  at least 6 units on every side of the mark. Do not place text or rules inside that space.
- Minimum sizes: wordmark and lockup at 140px wide or more; below that, use the mark. Mark at
  24px or more. App icon at 32px or more.

## Files

| File | Use |
| --- | --- |
| `assets/logo.svg` | Wordmark, light background |
| `assets/logo-dark.svg` | Wordmark, dark background |
| `assets/logo-lockup.svg` | Lockup, light background (same construction as the wordmark) |
| `assets/logo-lockup-dark.svg` | Lockup, dark background |
| `assets/logo-mark.svg` | Mark only, light background |
| `assets/logo-mark-dark.svg` | Mark only, dark background |
| `assets/app-icon.svg` | App icon tile |

The files sit flat in `assets/`, following the sibling packages in this ecosystem, instead of a
per-brand subdirectory. They are repository assets and are excluded from the crate archive.

## Do and do not

- Do use the light files on light backgrounds and the dark files on dark backgrounds.
- Do keep the dot, its position, and its radius unchanged.
- Do not recolor the wordmark or the dot outside the values above.
- Do not add gradients, shadows, outlines, or illustration to the wordmark.
- Do not move or remove the dot, stretch or condense the letters, or set the name in another font.
- Do not place the logo on a busy background that breaks the clear space.

## Status

No preview page is committed in this repository. Local PNG renders were used only to check that
the SVG files parse and draw correctly. This specification makes no trademark-clearance or
final-approval claim.
