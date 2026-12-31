# Behaviour in a browser

Observed in headless Chromium with Playwright by operating generated SVG files (as the top document,
from a `file:` address) and reading element attributes afterwards. The script itself was not read.
Other browsers, and SVGs inside an HTML page, are **not verified**.

## After loading

- **Fluid width** (no `image_width`): the `width` and `viewBox` attributes of the outer `svg` are
  removed, so the image fills the window. The width of `frames` becomes window width - 20, and
  `search` and `matched` move to `x` = window width - 10. The same happens on each window resize.
- **Fixed width**: the size stays as written.
- With a fluid width every label is fitted again (see "Labels"), and its `x` becomes
  `frame x% + 100*3/(width of frames)`, four decimals. The row `all` now has the label `all`.
  With a fixed width the labels stay as written until the first zoom.
- The query part of the address is applied: first the zoom (`x`, `y`), then the search (`s`).

## Pointing at a frame

- The `details` text becomes `name_type`, a space, and the full title of the frame, for example
  `Function: beta (45 samples, 45.00%)`. When the pointer leaves, it is one space again.
- The style rule `#frames > *:hover` draws a thin black outline.
- The `title` element gives the browser's own tooltip.

## Zoom

A click on a frame zooms to it:

| Frames | Result |
|---|---|
| The clicked frame | `x` 0, width 100% |
| Frames above it, within its range | Rescaled to its range, four decimals |
| Its ancestors | `x` `0.0%`, width `100.0%`, class `parent` (half transparent) |
| All others | class `hide` |

- Rows do not move; only the horizontal position changes. Labels are fitted again.
- `unzoom` ("Reset Zoom") loses its class `hide`.
- A click on an ancestor zooms out to that ancestor. A click on `all` shows everything, but
  "Reset Zoom" stays visible and the address keeps the position of `all`.
- A click on "Reset Zoom" restores all frames and hides the button.
- A click with Shift does the same as a plain click. A click with Ctrl, or with the right button,
  does not zoom.
- The scroll position does not change.
- Frames that are links (`<a>`, from `href`): a click follows the link and does not zoom.
  `details` shows the custom title.
- After a window resize the zoom stays.

## Labels

- The label is the title without its last part in brackets, plus a space.
- Room = width of the frame in pixels - 3.
- If the text fits, it is shown whole. The width of the rendered text is measured in the browser.
- Otherwise it is shortened, one character at a time, until it fits:
  - default (`Left`): `..` and the end of the name, for example `..here `;
  - `Right`: the start of the name and `..`, for example `gamma..`.
- If the frame is too narrow for two characters, the label is empty. For `monospace` the limit was
  the measured width of two characters + 3; for `Verdana` it was `2 * font_size * font_width + 3`.
  This rule is derived from five fonts and sizes; other fonts are **not verified**.

## Search

- "Search" is at 10% opacity until the pointer is on it.
- A click on it, Ctrl+F or F3 opens a prompt with the text
  `Enter a search term (regexp allowed, eg: ^ext4_)` and an empty field. The browser's own search is
  suppressed for these keys. Cmd+F, Escape, Enter and other keys do nothing.
- The term is a JavaScript regular expression, case sensitive, applied to the **whole title**
  (name, count and percentage). So `samples` matches everything, and `deep$` matches nothing.
- Only visible frames take part: after a zoom, hidden frames are not searched.
- Frames that match get `search_color` as `fill`. The old value is kept in the attribute
  `fg:orig_fill`.
- `matched` shows `Matched: P%`: the share of the view that has a match, one decimal. Nested
  matches count once. 100 is written without decimals: `Matched: 100%`.
- The button text becomes `Reset Search`, with class `show` (always opaque).
- A click on the button, or Ctrl+F or F3, during an active search ends the search instead of
  opening the prompt: colours return, the button says `Search` again, `matched` is emptied and hidden.
- If nothing matches, nothing changes. Cancel does nothing.
- An empty term matches everything.
- A term that is not a valid expression raises an error in the console; nothing changes.

**Quirks**

- After a zoom the highlights and the percentage are not computed again. A search in a zoomed view,
  followed by a zoom out, leaves other matching frames without highlight and the old percentage.

## Address

The state is written to the query of the page address, without adding to the history (the Back
button leaves the page).

| Parameter | Meaning |
|---|---|
| `x` | `fg:x` of the zoomed frame |
| `y` | `y` attribute of its rectangle |
| `s` | Search term, percent-encoded |

- Example: `?x=40&y=69&s=inner`. The order is x, y, s when written; any order is read.
- "Reset Zoom" removes `x` and `y`; "Reset Search" removes `s`.
- `x` and `y` are compared as text (`x=40.0` does not find frame 40). Both are needed.
- An `x`, `y` pair that belongs to no frame raises an error in the console and leaves the page
  unzoomed. An invalid `s` does the same.
- An empty `s` in the address is ignored. The part after `#` is not used.

## Global names

The page has the global functions `init`, `zoom`, `unzoom`, `search`, `search_prompt`,
`reset_search` and `update_text`, and the global objects `details` and `frames`. Only `init` is
required by the markup. No use of the others from outside is documented.
