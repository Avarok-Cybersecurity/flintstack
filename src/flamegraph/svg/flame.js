const byId = (id) => document.getElementById(id);
let svg, frames, details, unzoomButton, searchButton, matched, items, zoomed = null, term = null;

function init() {
  svg = document.documentElement.localName === "svg" ? document.documentElement : byId("frames").ownerSVGElement;
  frames = byId("frames");
  details = byId("details").firstChild;
  unzoomButton = byId("unzoom");
  searchButton = byId("search");
  matched = byId("matched");
  const nodes = frames.children;
  items = Array.from({ length: nodes.length }, (_, i) => {
    const [title, rect, text] = nodes[i].children;
    return {
      node: nodes[i], rect, text, title: title.textContent,
      start: +rect.getAttribute("fg:x"), width: +rect.getAttribute("fg:w"), y: +rect.getAttribute("y"),
      left: parseFloat(rect.getAttribute("x")), share: parseFloat(rect.getAttribute("width")),
      fill: rect.getAttribute("fill"), shown: true, hit: false,
    };
  });
  const itemOf = (event) => {
    let node = event.target;
    while (node && node.parentNode !== frames) node = node.parentNode;
    return node && items.find((item) => item.node === node);
  };
  svg.addEventListener("mouseover", (event) => {
    const item = itemOf(event);
    if (item) details.nodeValue = NAME_TYPE + " " + item.title;
  });
  svg.addEventListener("mouseout", (event) => { if (itemOf(event)) details.nodeValue = " "; });
  svg.addEventListener("click", (event) => {
    if (event.ctrlKey || event.button) return;
    if (event.target === unzoomButton || event.target.parentNode === unzoomButton) return unzoom();
    if (event.target === searchButton || event.target.parentNode === searchButton) return search_prompt();
    const item = itemOf(event);
    if (item && item.node.localName !== "a") zoom(item);
  });
  window.addEventListener("keydown", (event) => {
    if (event.key === "F3" || (event.ctrlKey && event.key.toLowerCase() === "f")) {
      event.preventDefault();
      search_prompt();
    }
  });
  if (FLUID) {
    svg.removeAttribute("width");
    svg.removeAttribute("viewBox");
    window.addEventListener("resize", resize);
    resize();
  }
  const query = new URLSearchParams(location.search);
  if (query.has("x") && query.has("y")) {
    const at = (item, name) => item.rect.getAttribute(name);
    const item = items.find((i) => at(i, "fg:x") === query.get("x") && at(i, "y") === query.get("y"));
    if (item) zoom(item);
    else console.error("flame graph: no frame at x=" + query.get("x") + ", y=" + query.get("y"));
  }
  if (query.get("s")) search(query.get("s"));
}

function resize() {
  const width = window.innerWidth;
  frames.setAttribute("width", Math.max(width - 2 * PAD, 1));
  searchButton.setAttribute("x", width - PAD);
  matched.setAttribute("x", width - PAD);
  place();
}

// Puts every frame where the current zoom wants it, then fits the labels.
function place() {
  const pixels = frames.width.baseVal.value;
  const inverted = items.length > 1 && items.some((item) => item.y > rootOf().y);
  for (const item of items) {
    let x = item.left, share = item.share, parent = false;
    item.shown = true;
    if (zoomed) {
      const end = zoomed.start + zoomed.width;
      const inside = item.start >= zoomed.start && item.start + item.width <= end;
      const above = inverted ? item.y > zoomed.y : item.y < zoomed.y;
      if (item === zoomed) [x, share] = [0, 100];
      else if (above) {
        item.shown = inside && (item.width > 0 || zoomed.width === 0) && !(item.start === end && zoomed.width > 0);
        [x, share] = [100 * (item.start - zoomed.start) / zoomed.width, 100 * item.width / zoomed.width];
      } else {
        parent = item.y !== zoomed.y && item.start <= zoomed.start && item.start + item.width >= end;
        item.shown = parent;
        [x, share] = [0, 100];
      }
    }
    item.node.classList.toggle("hide", !item.shown);
    item.node.classList.toggle("parent", parent);
    item.x = x;
    item.room = pixels * share / 100 - 3;
    if (!item.shown) continue;
    item.rect.setAttribute("x", x.toFixed(4) + "%");
    item.rect.setAttribute("width", share.toFixed(4) + "%");
    item.text.setAttribute("x", (x + 300 / pixels).toFixed(4) + "%");
  }
  fit(items.filter((item) => item.shown));
}

const rootOf = () => items.reduce((a, b) => (b.width > a.width ? b : a));

// All writes come before all measurements, so that the browser lays the page out once per round.
function fit(list) {
  const todo = [];
  for (const item of list) {
    const label = item.title.replace(/\([^(]*\)$/, "");
    if (item.room < 2 * CHAR_WIDTH) item.text.textContent = "";
    else {
      item.text.textContent = label;
      if (label.trim()) todo.push([item, label]);
    }
  }
  const lengths = todo.map(([item]) => item.text.getComputedTextLength());
  const cut = [];
  todo.forEach(([item, label], i) => {
    if (lengths[i] <= item.room) return;
    item.text.textContent = KEEP_END ? ".." + label : label + "..";
    cut.push([item, label]);
  });
  const texts = cut.map(([item, label]) => {
    const dots = item.text.getSubStringLength(KEEP_END ? 0 : label.length, 2);
    // The largest part of the label that fits next to the dots, by halving.
    let low = 0, high = label.length;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      const from = KEEP_END ? 2 + label.length - middle : 0;
      if (dots + item.text.getSubStringLength(from, middle) <= item.room) low = middle;
      else high = middle - 1;
    }
    if (low < 1) return "";
    return KEEP_END ? ".." + label.slice(label.length - low) : label.slice(0, low) + "..";
  });
  cut.forEach(([item], i) => { item.text.textContent = texts[i]; });
}

function zoom(item) {
  zoomed = item;
  unzoomButton.classList.remove("hide");
  place();
  if (term !== null) mark();
  remember({ x: item.rect.getAttribute("fg:x"), y: item.rect.getAttribute("y") });
}

function unzoom() {
  zoomed = null;
  unzoomButton.classList.add("hide");
  place();
  if (term !== null) mark();
  remember({ x: null, y: null });
}

function search_prompt() {
  if (term !== null) return reset_search();
  const answer = prompt("Search the names, counts and percentages (a regular expression, for example ^parse_)", "");
  if (answer !== null) search(answer);
}

function search(text) {
  const expression = new RegExp(text);
  if (!items.some((item) => item.shown && expression.test(item.title))) return;
  term = expression;
  mark();
  searchButton.classList.add("show");
  searchButton.firstChild.nodeValue = "Reset Search";
  remember({ s: text });
}

// Colours the matches in view and adds up the share of the view that they cover.
function mark() {
  const hits = [];
  for (const item of items) {
    const hit = term !== null && item.shown && term.test(item.title);
    if (hit) hits.push(item);
    if (hit === item.hit) continue;
    item.hit = hit;
    item.rect.setAttribute("fill", hit ? MATCH_COLOR : item.fill);
    if (hit) item.rect.setAttribute("fg:orig_fill", item.fill);
    else item.rect.removeAttribute("fg:orig_fill");
  }
  const whole = zoomed || rootOf();
  let covered = 0, end = whole.start;
  hits.sort((a, b) => a.start - b.start || b.width - a.width);
  for (const { start, width } of hits) {
    const from = Math.max(start, end), to = Math.min(start + width, whole.start + whole.width);
    if (to > from) [covered, end] = [covered + to - from, to];
  }
  const share = whole.width ? 100 * covered / whole.width : 0;
  matched.classList.toggle("hide", term === null);
  matched.firstChild.nodeValue = term === null ? " " : "Matched: " + (share === 100 ? "100" : share.toFixed(1)) + "%";
}

function reset_search() {
  term = null;
  mark();
  searchButton.classList.remove("show");
  searchButton.firstChild.nodeValue = "Search";
  remember({ s: null });
}

// Keeps the state in the address, so that a copied link opens the same view.
function remember(changes) {
  const query = new URLSearchParams(location.search);
  for (const [name, value] of Object.entries(changes)) {
    if (value === null) query.delete(name);
    else query.set(name, value);
  }
  const text = query.toString();
  try {
    history.replaceState(null, "", location.pathname + (text && "?" + text) + location.hash);
  } catch (error) {
    // A page without an address of its own, such as a sandboxed frame, has nowhere to keep it.
  }
}
