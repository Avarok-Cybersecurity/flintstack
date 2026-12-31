"""Point the `inferno = { ... }` line of a Cargo.toml at flintstack, keeping its other keys."""
import os
import re
import sys

path = sys.argv[1]
text = open(path, encoding="utf-8").read()
source = f'package = "flintstack", path = "{os.environ["FLINTSTACK_PATH"]}", version = "{os.environ["FLINTSTACK_VERSION"]}"'
text, count = re.subn(r'(?m)^(inferno = \{ )version = "[^"]*"', lambda m: m.group(1) + source, text)
if count != 1:
    sys.exit(f"{path}: expected one inferno line, changed {count}")
open(path, "w", encoding="utf-8").write(text)
