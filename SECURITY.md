# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/flintstack/security/advisories/new>.

Include the flintstack version or commit, the command or the calls, and a small input that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

flintstack reads profiler output and writes text or SVG. The input is not trusted: function names
come from the profiled program. The SVG holds a script and is often opened in a browser.

**In scope**, for any input:

- memory unsafety of any kind (none should be possible without `unsafe`; report anything that
  suggests otherwise, including a soundness bug in a dependency);
- a panic, a hang, or memory use out of proportion to the input;
- a name, title or option value that ends an attribute or element of the SVG, or runs as script.

**Out of scope:**

- Attribute files (`--nameattr`, `FuncFrameAttrsMap`): they exist to put attributes and links into
  the graph. Do not take them from someone you do not trust.
- Behaviour that is documented in `docs/COMPAT.md`.
