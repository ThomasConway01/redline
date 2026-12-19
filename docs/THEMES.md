# Themes: pick one, tweak one, or make your own

Redline ships with **25 themes** and loads any number of **your own** from small JSON files.
You don't need to know Rust or rebuild anything. If you can edit a text file, you can make a theme.

<img src="images/themes.png" alt="Twelve of Redline's built-in themes" width="100%">

- [Switching themes](#switching-themes)
- [Make your own in 2 minutes](#make-your-own-in-2-minutes)
- [The theme file, explained](#the-theme-file-explained)
- [What every colour paints](#what-every-colour-paints)
- [Rich vs Minimal style](#rich-vs-minimal-style)
- [Tips for a good-looking theme](#tips-for-a-good-looking-theme)
- [Troubleshooting](#troubleshooting)
- [Share your theme](#share-your-theme)
- [All built-in themes](#all-built-in-themes)

---

## Switching themes

Any of these works:

- **Settings → Theme**: click a preview.
- **`Ctrl+T`** (`⌘T` on macOS) cycles through every theme, including yours.
- **Command line**: `redline --theme nord`. Run `redline --list-themes` to see every id.

Your choice is saved automatically.

---

## Make your own in 2 minutes

1. **Start from a theme you like.** Select it in **Settings → Theme**.
2. **Click _Export current_** (under the theme previews, in *Your own themes*).
   Redline writes a file such as `my-nord.json` into your themes folder and opens that folder for you.
3. **Open the file in any text editor** (Notepad, TextEdit, VS Code…). It looks like this:

   ```json
   {
     "name": "Nord (custom)",
     "base": "nord",
     "dark": true,
     "style": "rich",
     "colors": {
       "accent": "#88C0D0",
       "bg": "#2E3440",
       "...": "..."
     }
   }
   ```

4. **Change some colours** and the `name`, then save the file.
   Any colour picker gives you a `#RRGGBB` value: try [colorhunt.co](https://colorhunt.co) or your editor's built-in picker.
5. **Back in Redline, click _Reload_.** Your theme appears in the gallery under its new name. Click it. Done.

Edit → save → **Reload** as often as you like; there's no need to restart.

### Where the themes folder is

| OS | Folder |
|---|---|
| Windows | `%APPDATA%\Redline\themes` (paste that into Explorer's address bar) |
| macOS | `~/Library/Application Support/Redline/themes` |
| Linux | `~/.config/Redline/themes` |

**Settings → Your own themes → Open folder** takes you straight there. Any `*.json` file in the folder is loaded at start-up and on **Reload**.

> **Tip:** the [`examples/themes`](../examples/themes) folder in this repo has ready-made themes
> (*Ocean*, *Terminal Amber*, *Redline but purple*). Copy one into your themes folder to try it, or use it as a starting point.

---

## The theme file, explained

Every field is optional. The smallest useful theme changes a single colour:

```json
{
  "name": "Redline, but purple",
  "base": "redline",
  "colors": { "accent": "#A78BFA" }
}
```

| Field | What it does | Default |
|---|---|---|
| `name` | The name shown in the gallery. | The file name |
| `base` | A **built-in** theme id to start from. Any colour you don't list comes from here. Run `redline --list-themes` for ids. | `minimal` (or `minimal-light` if `dark` is `false`) |
| `dark` | `true` for a dark theme, `false` for a light one. Controls scrollbars, text selection, tooltips and other system-drawn bits. | Same as `base` |
| `style` | `"rich"` (glowing gauges, tick marks, red-zone arcs) or `"minimal"` (flat, thin, quiet). See [below](#rich-vs-minimal-style). | Same as `base` |
| `colors` | Any of the 15 colours below, as `"#RRGGBB"`. | Same as `base` |

**The theme's id** (used by `--theme` and the API's `?theme=`) is the file name without `.json`, lower-cased, with spaces turned into dashes.
`My Ocean.json` → `my-ocean`. If it clashes with a built-in id, Redline adds `custom-` in front.

---

## What every colour paints

<img src="images/hero.png" alt="Redline's overview page for reference" width="100%">

| Key | Paints | Tip |
|---|---|---|
| `bg` | The main window background behind the cards. | Darkest (or lightest) colour in the theme. |
| `sidebar` | The navigation column on the left. | Same as `bg`, or a shade darker. |
| `surface` | Cards: provider cards, stat tiles, charts, settings. | A step lighter than `bg` on dark themes. |
| `surface2` | Things *inside* cards: gauge and bar tracks, buttons, inputs, the active sidebar row. | A step lighter than `surface`. |
| `border` | Card outlines, dividers and button outlines. | Barely visible is right. |
| `text` | Headings, numbers and the main text. | High contrast against `surface`. |
| `text_dim` | Labels and secondary text. | ~65% of the way from `bg` to `text`. |
| `text_faint` | Hints, timestamps, axis labels. | ~40% of the way from `bg` to `text`. |
| `accent` | The theme's signature colour: active page marker, toggles, sliders, selection, the "tokens" charts and heatmap. | The colour people will remember your theme by. |
| `ok` | Healthy states: the "Live" dot, positive changes. | A green that suits the palette. |
| `warn` | Limits past your **warning** threshold (80% by default). | Amber or yellow. |
| `danger` | Limits past your **redline** threshold (95% by default), errors, the red zone on gauges. | Red. Keep it obviously "bad". |
| `claude` | Claude's gauges, bars, chart series and sidebar dot. | Warm (Anthropic's clay orange by default). |
| `codex` | Codex's gauges, bars, chart series and sidebar dot. | Cool blue by default. |
| `antigravity` | Antigravity's gauges, bars, chart series and sidebar dot. | Teal or green by default. |

You can also write `#RRGGBBAA` (with alpha), though fully opaque colours look best.

---

## Rich vs Minimal style

`style` changes how the gauges and cards are *drawn*, independent of colours.

| `"rich"` | `"minimal"` |
|---|---|
| Thick glowing arc, tick marks, an amber and red zone, a knob at the tip | Thin flat arc, one hairline at your redline threshold, no glow |
| Rounder cards (16 px) | Tighter cards (10 px) |
| Built-ins: Redline, Nord, Dracula, Synthwave… | Built-ins: Minimal, Minimal Light, GitHub Dark & Light, High Contrast |

Any colours work with either style, so try `"style": "minimal"` on your favourite palette.

---

## Tips for a good-looking theme

- **Build a ladder of 4 backgrounds:** `bg` → `surface` → `surface2` → `border`, each a small step apart. This one thing makes most themes look "designed".
- **Keep the three provider colours apart.** You should be able to tell Claude, Codex and Antigravity apart at a glance in the charts, including for colour-blind users. Vary brightness as well as hue.
- **Keep `warn` and `danger` loud.** They are the whole point of a usage dashboard.
- **Check text contrast.** `text` on `surface` should pass 4.5:1. [WebAIM's checker](https://webaim.org/resources/contrastchecker/) takes two hex codes.
- **Light themes:** set `"dark": false` and use a `base` that's light (`daylight`, `paper`, `minimal-light`, `github-light`…).
- **See it with real-looking data:** run `redline --demo --theme <your-id>` to preview with simulated usage.

---

## Troubleshooting

| What you see | Why | Fix |
|---|---|---|
| A message *"Theme file skipped: my-theme.json: …"* (or *"Skipped …"* after Reload) | The file isn't valid JSON, or a value is wrong. The message names the line and column, or the key. | Common culprits: a missing comma, a trailing comma after the last item, or a missing quote. Paste the file into [jsonlint.com](https://jsonlint.com) to find the spot. |
| *unknown colour `background`* | Only the 15 keys in the table above are allowed. | Rename it (here: `bg`). |
| *`accent`: `red` is not a #RRGGBB colour* | Names like `red` aren't supported. | Use a hex value: `#FF0000`. |
| My theme isn't in the gallery | The file isn't in the themes folder, doesn't end in `.json`, or you haven't reloaded. | Use **Open folder** to check the location, then click **Reload**. |
| My changes don't show | Redline reads theme files on start-up and on **Reload**. | Save the file, then click **Reload**. |

Still stuck? Ask in [Discord](https://discord.gg/R6eGdTGpnB). Paste the file and we'll take a look.

---

## Share your theme

Made something nice? Please share it:

- **Quickest:** post the JSON (and a screenshot from `redline --demo --theme <id> --screenshot theme.png`) in the
  [Discord](https://discord.gg/R6eGdTGpnB) or [GitHub Discussions](https://github.com/ThomasConway01/redline/discussions).
- **Add it to the examples:** open a pull request that adds your file to [`examples/themes/`](../examples/themes). Tests check that every example loads.
- **Make it a built-in:** themes that are popular and well-balanced can become built-ins. Add a `Palette` to `THEMES` in [`src/theme.rs`](../src/theme.rs) (copy an existing one) and open a PR. Unique ids are enforced by a test.

---

## All built-in themes

| id | Name | Light / dark | Style |
|---|---|---|---|
| `redline` | Redline (default) | dark | rich |
| `minimal` | Minimal | dark | minimal |
| `minimal-light` | Minimal Light | light | minimal |
| `midnight` | Midnight | dark | rich |
| `graphite` | Graphite | dark | rich |
| `daylight` | Daylight | light | rich |
| `paper` | Paper | light | rich |
| `nord` | Nord | dark | rich |
| `dracula` | Dracula | dark | rich |
| `catppuccin-mocha` | Catppuccin Mocha | dark | rich |
| `catppuccin-latte` | Catppuccin Latte | light | rich |
| `tokyo-night` | Tokyo Night | dark | rich |
| `gruvbox` | Gruvbox | dark | rich |
| `rose-pine` | Rosé Pine | dark | rich |
| `solarized-light` | Solarized Light | light | rich |
| `synthwave` | Synthwave | dark | rich |
| `phosphor` | Phosphor | dark | rich |
| `github-dark` | GitHub Dark | dark | minimal |
| `github-light` | GitHub Light | light | minimal |
| `one-dark` | One Dark | dark | rich |
| `monokai` | Monokai | dark | rich |
| `everforest` | Everforest | dark | rich |
| `kanagawa` | Kanagawa | dark | rich |
| `sakura` | Sakura | light | rich |
| `high-contrast` | High Contrast | dark | minimal |

Themes also apply to the [local API](API.md): Stream Deck keys and badges accept `?theme=<id>`, including your own theme ids.
