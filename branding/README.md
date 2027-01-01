# UPLink Branding

Design tokens, color palette, typography, and SVG circular emblem used by the
UPLink GitHub Pages API Explorer (`docs/`, repository `UPLinkMCP`).

> [!NOTE]
> Unofficial developer documentation styling inspired by the University of the
> Philippines palette (`crs.upd.edu.ph`) and circular 1908 seal motif. Not
> affiliated with or endorsed by the University of the Philippines.

## Assets

| File | Purpose |
|---|---|
| `tokens.css` | Canonical CSS custom properties for light and dark themes |
| `logo.svg` | Circular Interlock Chain emblem in UP Maroon, Forest Green, Cream, and Gold |
| `favicon.svg` | Simplified 64x64 Interlock Chain SVG favicon for crisp small-size rendering |

## Color Palette

| Token | Hex | Reference |
|---|---|---|
| `--up-maroon` | `#7B1113` | Core seal maroon field |
| `--up-maroon-deep` | `#540A0C` | Gradient anchor & dark header depth |
| `--up-oxblood` | `#391009` | `crs.upd.edu.ph/stylesheets/layout.css` primary accent |
| `--up-crimson` | `#9D090C` | `crs.upd.edu.ph/stylesheets/status.css` error border |
| `--up-green` | `#014421` | Seal outer ring & shield base |
| `--up-green-bright` | `#118844` | `crs.upd.edu.ph/stylesheets/status.css` success foreground |
| `--up-gold` | `#D4A63A` | Seal double rim, typography, eagle & shield trim |
| `--up-umber` | `#695949` | `crs.upd.edu.ph` tab accent |
| `--up-sand` | `#A88F75` | `crs.upd.edu.ph` inactive tab accent |

## Typography

- **Sans**: `Inter`, falling back to system UI sans (`-apple-system`, `Segoe UI`, `Roboto`, `Arial`) — replacing CRS's legacy `Arial / Trebuchet MS` with modern legibility while keeping crisp fallbacks.
- **Mono**: `JetBrains Mono`, falling back to `ui-monospace`, `SFMono-Regular`, `Menlo`, `Consolas`.

## Usage in GitHub Pages

`docs/index.html` and `docs/app.js` reference `../branding/` so previewing
`docs/index.html` directly from the repository works out of the box without
duplicating files. `scripts/build-pages.sh` copies `docs/` and `branding/` into
`dist/pages/` and rewrites `../branding/` to `./branding/` for GitHub Pages.
