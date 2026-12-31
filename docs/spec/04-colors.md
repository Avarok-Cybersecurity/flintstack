# Colours

Every formula was derived from output colours and then checked: 20,000 names per palette in random,
hash and deterministic mode, without a mismatch.

## Which rule applies

For each frame that is written, in emission order, the first rule that fits:

1. Name `--`: 160,160,160. Name `-`: 200,200,200.
2. `color_diffusion`: the width rule below.
3. The frame has a delta: the differential rule below.
4. A palette map is set and holds the name: the stored colour.
5. The palette, with three numbers `v1, v2, v3` in 0..1 from the mode: `hash` if set, else
   `deterministic` if set, else random. With a palette map, the result is then stored in it.

The name is the full name, annotation included. The row `all` uses the empty string as its name.

## Palettes

A palette has a base and a range for each channel. Channel = base + integer part of
(range x v), where the product is computed in 32-bit floats.

| Palette | Red | Green | Blue |
|---|---|---|---|
| `hot` | 205 + 50·v3 | 0 + 230·v1 | 0 + 55·v2 |
| `mem` | 0 | 190 + 50·v2 | 0 + 210·v1 |
| `io` | 80 + 60·v1 | 80 + 60·v1 | 190 + 55·v2 |
| `red` | 200 + 55·v1 | 50 + 80·v1 | 50 + 80·v1 |
| `green` | 50 + 60·v1 | 200 + 55·v1 | 50 + 60·v1 |
| `blue` | 80 + 60·v1 | 80 + 60·v1 | 205 + 50·v1 |
| `aqua` | 50 + 60·v1 | 165 + 55·v1 | 165 + 55·v1 |
| `yellow` | 175 + 55·v1 | 175 + 55·v1 | 50 + 20·v1 |
| `purple` | 190 + 65·v1 | 80 + 60·v1 | 190 + 65·v1 |
| `orange` | 190 + 65·v1 | 90 + 65·v1 | 0 |

`java`, `js`, `perl`, `python`, `rust` and `wakeup` choose one of these for each name; see
"Semantic palettes".

## The three numbers

**Random.** A 64-bit xorshift generator, `x ^= x << 13; x ^= x >> 7; x ^= x << 17`, starts at
1234 for every graph. Each step gives `x / 2^64` as a 32-bit float. Each frame that reaches rule 5
takes three steps, for v1, v2 and v3, also when its palette uses only v1. Frames coloured by rules
1 to 4 take none.

**Deterministic.** `h` is the 64-bit FNV-1a hash of the UTF-8 bytes of the name (offset basis
`0xcbf29ce484222325`, prime `p = 0x100000001b3`). With wrapping products: v1 = `h / 2^64`,
v2 = `h*p / 2^64`, v3 = `h*p*p / 2^64`, each as a 32-bit float.

**Hash.** Similar beginnings give similar colours. For a byte string:

1. If it holds a backtick after its first byte, drop everything up to and including the first
   such backtick.
2. Take at most three bytes, numbered i = 0, 1, 2, with weight `w = 0.7^i` and modulus `m = 10 + i`.
3. The value is `1 - sum(w * (byte mod m) / (m - 1)) / (1 + sum(w))`, in 32-bit floats.

v1 is the value of the name. v2 and v3 are both the value of the reversed name; it is reversed
first, then step 1 applies to the reversed bytes. The empty name gives 1, 1, 1, so `all` in `hot`
is 255,230,55.

## Semantic palettes

The first rule that fits. "Ends" and "starts" refer to the full name.

**java**

1. Ends `_[j]`: green. Ends `_[i]`: aqua. Ends `_[k]`: orange.
2. Contains `::`: yellow.
3. Contains `/`; or contains `.` and does not start with `[`; or its first letter, after an
   optional leading `L`, is an ASCII capital: green. (`Foo`, `LFoo`, `F`, `LB` fit; `L`, `Lb` do not.)
4. Otherwise red.

**js**

1. Only white space, and not empty: green.
2. Ends `_[k]`: orange. Ends `_[j]`: green if it contains `/`, else aqua.
3. Contains `::`: yellow. Contains `:`: aqua.
4. Contains `/node_modules/`: purple.
5. Contains `/` and, somewhere after it, `.js`: green.
6. Otherwise red.

**perl**

1. Ends `_[k]`: orange.
2. Contains `Perl` or `.pl`: green.
3. Contains `::`: yellow.
4. Otherwise red.

**python** (path parts are separated by `/` or `\`)

1. A path part is `site-packages`: aqua.
2. A path part is `python` or `Python` followed only by digits and dots; or the name starts with
   `<built-in`, `<method` or `<frozen`: yellow.
3. Otherwise red.

**rust** (everything up to the first backtick is dropped first)

1. Starts with `<core::future::from_generator::GenFuture<T>`: aqua.
2. Starts with `std::`, `core::` or `alloc::`, with or without one `<` before it: orange.
3. Contains `::`: aqua.
4. Otherwise yellow.

**wakeup**: always aqua.

**Quirk:** the annotation `_[w]` has no colour of its own in any palette.

## Width rule (`color_diffusion`)

With `k = floor(2000 * sqrt(width / total))`, the colour is `255, q, q`, where
`q = floor((500000 - 150*k) / 2000)`: 250 for the narrowest frame, 100 for the full width.

## Differential rule

With `d` the delta (after `negate_differentials`) and `m` the largest absolute delta:

- `d = 0`: 250,250,250
- `d > 0`: 255,c,c
- `d < 0`: c,c,255

where `c = 100 + floor(150 * (m - |d|) / m)`.

## Background

`bgcolors` wins. Otherwise the palette decides:

| Palette | Background |
|---|---|
| `mem` | green |
| `io`, `wakeup` | blue |
| `hot`, `java`, `js`, `perl`, `python`, `rust` | yellow |
| `aqua`, `blue`, `green`, `orange`, `purple`, `red`, `yellow` | grey |

| Background | Top | Bottom |
|---|---|---|
| yellow | `#eeeeee` | `#eeeeb0` |
| blue | `#eeeeee` | `#e0e0ff` |
| green | `#eef2ee` | `#e0ffe0` |
| grey | `#f8f8f8` | `#e8e8e8` |
| flat colour | `#rrggbb` | the same |

## Palette map file

One entry per line, `NAME->rgb(R,G,B)`. The writer sorts by name and writes no spaces.

- The reader accepts spaces, a leading `+` and leading zeros at the numbers, and blanks after `)`.
  The values must fit in 0..255. The name keeps its spaces.
- Every other line, also a blank one, is skipped, and one warning gives the count:
  `Ignored N lines with invalid format`.
- Of two entries with one name, the later wins.
- **Quirk:** a name that contains `->` is written but cannot be read back.
- `load_from_file_or_empty` gives an empty map if the file does not exist. Other file errors are
  returned.
- The row `all` is stored under an empty name.
