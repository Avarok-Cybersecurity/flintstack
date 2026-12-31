# SVG layout

A Python model of these rules matched the original byte for byte, script text excluded, in 1,800 of
1,800 random cases (options and input mixed). The files in `cases/flamegraph/` show each element.

Symbols: `fs` = `font_size`, `fh` = `frame_height`, `fw` = `font_width`, `W` = image width
(1200 if `image_width` is `None`), `T` = total, `D` = number of rows left after culling (the `all`
row included). `/` between integers rounds down.

## Geometry

| | Straight | Inverted |
|---|---|---|
| `top` | `3*fs` | `4*fs + 4` |
| `bottom` | `2*fs + 10` | `fs + 10` |

With a subtitle `top` grows by `2*fs`. The image height is `H = D*fh + top + bottom`.
Side padding is 10.

| Value | Formula |
|---|---|
| Frame `y`, straight | `H - bottom - (depth+1)*fh + 1` |
| Frame `y`, inverted | `top + depth*fh` |
| Frame height | `fh - 1` |
| Frame `x`, percent | `100*start/T`, four decimals |
| Frame width, percent | `100*width/T`, four decimals |
| Label `x`, percent | `100*start/T + 100*3/W`, four decimals |
| Label `y` | `3 + (y + (y + fh - 1)) / 2` in floating point, two decimals |

**Quirk:** values are unsigned. `frame_height` 0 or a width under 20 gives very large numbers in
release builds.

## Document

The parts follow each other with no white space, except where the style text has line ends. There is
no newline at the end of the file.

1. `<?xml version="1.0" standalone="no"?>`
2. `<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">`
3. `<svg version="1.1" width="W" height="H" onload="init(evt)" viewBox="0 0 W H" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:fg="http://github.com/jonhoo/inferno">`
4. `<!--Flame graph stack visualization. See https://github.com/brendangregg/FlameGraph for latest version, and http://www.brendangregg.com/flamegraphs.html for examples.-->`
5. `<!--NOTES: ` + escaped `notes` + `-->`
6. `<defs><linearGradient id="background" y1="0" y2="1" x1="0" x2="0"><stop stop-color="C1" offset="5%"/><stop stop-color="C2" offset="95%"/></linearGradient></defs>`
   (C1 and C2: `04-colors.md`)
7. The style element (below)
8. `<script type="text/ecmascript"><![CDATA[` script `]]></script>`
9. `<rect x="0" y="0" width="100%" height="H" fill="url(#background)"/>`
10. The control texts (below)
11. `<svg id="frames" x="10" width="W-20" total_samples="T">` frames `</svg>`
12. `</svg>`

The width in items 3 and 11 is a number also when the width is fluid; the script changes it.

### Style

`<style type="text/css">`, newline, these lines, each with a newline at its end, `</style>`:

```css
text { font-family:FONT; font-size:{fs}px }
#title { text-anchor:middle; font-size:{fs+5}px; }
#matched { text-anchor:end; }
#search { text-anchor:end; opacity:0.1; cursor:pointer; }
#search:hover, #search.show { opacity:1; }
#subtitle { text-anchor:middle; font-color:rgb(160,160,160); }
#unzoom { cursor:pointer; }
#frames > *:hover { stroke:black; stroke-width:0.5; cursor:pointer; }
.hide { display:none; }
.parent { opacity:0.5; }
```

- FONT is `font_type` as it is for `monospace`, `serif`, `sans-serif`, `cursive` and `fantasy`.
  Any other name is in double quotes, with `\` before each `"` and `\`. **Quirk:** it is not
  escaped for XML.
- With a stroke colour, one more line follows the `#title` line:
  `#frames > g > rect { stroke:rgb(R,G,B); stroke-width:1; }`.

### Control texts, in this order

`U` is `fill="rgb(R,G,B)"` with `uicolor`. `y` values have two decimals.

| Element | Attributes after `id` | Text |
|---|---|---|
| `title` | `U x="50.0000%" y="2*fs"` | `title` |
| `subtitle` (only if set) | `x="50.0000%" y="4*fs"` (no fill) | `subtitle` |
| `details` | `U x="10" y=...` | one space |
| `unzoom` | `class="hide" U x="10" y="2*fs"` | `Reset Zoom` |
| `search` | `U x="W-10" y="2*fs"` | `Search` |
| `matched` | `U x="W-10" y="H - bottom/2"` | one space |

`details` has `y = H - bottom/2` (straight), or `3*fs + 4` plus `2*fs` with a subtitle (inverted).
**Quirk:** `matched` stays at the bottom when the graph is inverted.

The library writes `title` as given. The program replaces the default title in some modes
(`09-cli.md`).

## Frames

```
<g><title>TITLE</title><rect x="X%" y="Y" width="P%" height="h" fill="rgb(R,G,B)" fg:x="start" fg:w="width"/><text x="LX%" y="LY">LABEL</text></g>
```

`fg:x` and `fg:w` are raw counts, not scaled by `factor`. The order is in `02-folded-input.md`.

**Annotation.** For TITLE and LABEL one annotation (`_[k]`, `_[j]`, `_[i]`, `_[w]`) is removed from
the end of the name. Colours, the palette map and frame attributes use the full name.

**TITLE.** Let `n = round(width * factor)` (halves up, never below 0), written with `,` between
groups of three digits, and `C = count_name`.

- Row `all`: `all (n C, 100%)`
- Other frames: `name (n C, P%)`, with `P = 100*n / (T*factor)`, two decimals.
- With a delta `d`: `name (n C, P%; Q%)`, with `Q = 100*d / (T*factor)`, two decimals and a sign:
  `+1.20%`, `-1.20%`; delta 0 gives `0.00%`. **Quirk:** `d` is not multiplied by `factor`.
- **Quirk:** `factor` 0 gives `NaN%`.

**LABEL.** `fit = floor(W * (width percent / 100) / (fs * fw))`.

- Row `all`, or `fit < 3`: empty text.
- If the name has fewer than `fit` bytes (UTF-8): the whole name. A name of exactly `fit` bytes is cut.
- Otherwise the first `fit - 2` characters and `..`.

The text is always cut at its end, also with `TextTruncateDirection::Left`; the direction only
changes what the script does later.

**Escaping.** In text, attributes and the notes comment: `&amp; &lt; &gt; &quot; &apos;`. Control
characters are written as they are.

## Frame attributes (`func_frameattrs`)

File format: one function per line. Lines are trimmed, blank lines skipped. The name comes first,
then fields separated by tabs, each `attribute=value`; both sides are trimmed.

| Attribute | Effect |
|---|---|
| `title` | Replaces the whole TITLE; may be empty |
| `href` | The frame is `<a xlink:href="...">...</a>` instead of `<g>...</g>` |
| `target`, `class`, `id` | Written on the element |
| `g_extra`, `a_extra` | Accepted and ignored |
| other | Warning `invalid attribute X found for F` |

- The attributes are written in the order of the file. With `href` and no `target`,
  `target="_top"` is added at the end.
- A field without `=`, or with an empty attribute name, is ignored.
- A repeated attribute: the last value wins, with the warning
  ``duplicate attribute `class` in nameattr file for `F`; replacing value "a" with "b"``.
- The function name must equal the full name, annotation included.
- Several lines for one function are combined, as if their fields were on one line.

## Pretty form (`pretty_xml`)

Every element, comment and declaration starts on its own line with four spaces per level. Text
content is not broken. The style text keeps its lines without indentation. No newline at the end.
See `cases/flamegraph/pretty`.

## Error image

When there are no samples: items 1 to 5 with `H = 5*fs`, then
`<text x="50.0000%" y="{2*fs}">ERROR: No valid input provided to flamegraph</text></svg>` with `y`
in two decimals. No definitions, style or script. Width, notes and the pretty form still apply.

## What a script needs

These options, and no others, change the script text: `image_width` (present or not, and its
value), `font_size`, `font_width`, `name_type`, `search_color`, `text_truncate_direction`,
`direction`. A script for this layout therefore needs them, the padding 10, a global function
`init` (called by `onload`), and the element ids `details`, `unzoom`, `search`, `matched` and
`frames`. The `frames` element gives `total_samples`; each frame gives `fg:x` and `fg:w`.

## Variation between runs

None. The same input and options give the same bytes, random colours included.
