// Loaded before main.js. Event handlers run after the shared notch state is ready.
const shelf = document.querySelector(".shelf");
const filters = document.querySelector(".filters");
const clipMenu = document.querySelector(".clip-menu");
const clipSearch = document.querySelector(".clip-bar input");
const groups = ["Work", "Ideas", "Email", "Private"];
const kinds = ["All", "Pinned", "Links", "Text", "Code", "Images", "Colors", "Files", ...groups];
let filter = "All", lastItems, lastQuery, draggingOut = false, clearTimer;

function buildShortcuts(hidden) {
  const cards = [
    ["audio", "Audio", "Volume mixer", "M3 10v4m4-9v14m5-17v20m5-16v12m4-9v6"],
    ["camera", "Camera", "Photo & video", "M2 7h5l2-3h6l2 3h5v13H2z M16 13a4 4 0 1 1-8 0 4 4 0 0 1 8 0"],
    ["capture", "Capture", "Snip & record", "M8 3H3v5m13-5h5v5M3 16v5h5m8 0h5v-5M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0"],
    ["calculator", "Calculator", "Quick maths", "M5 2h14v20H5zM8 6h8M9 11h1m4 0h1m-6 4h1m4 0h1m-6 4h1m4 0h1"]
  ];
  const extra = OPTIONAL_TABS.map(t => t.id).filter(id => id !== "capture" && hidden.includes(id));
  $(".view.quick").innerHTML = '<div class="launchers">' + cards.map(([id, name, hint, path]) =>
    `<button data-launch="${id}"><svg viewBox="0 0 24 24"><path d="${path}"/></svg><b>${name}</b><small>${hint}</small></button>`
  ).join("") + '</div><div class="more-tabs">' + extra.map(id => {
    const tab = $('.tabs [data-tab="' + id + '"]');
    return `<button data-launch="${id}">${tab.innerHTML}${tab.dataset.tip}</button>`;
  }).join("") + '</div>';
  document.querySelectorAll(".tabs [data-tab]").forEach(b => b.hidden = extra.includes(b.dataset.tab) || (b.dataset.tab === "capture" && hidden.includes("capture")));
  // Every tab turned on (10 icons): slimmer buttons so the row still fits between date and clock.
  $(".tabs").classList.toggle("many", [...document.querySelectorAll(".tabs [data-tab]")].filter(b => !b.hidden).length > 9);
  SIZES.quick[1] = extra.length > 3 ? 240 : extra.length ? 208 : 164;
}
document.querySelector(".quick").onclick = e => {
  const kind = e.target.closest("button")?.dataset.launch;
  if (!kind) return;
  const tab = $('.tabs [data-tab="' + kind + '"]');
  if (tab) tab.click();
  else invoke("connection_settings", {kind}).catch(() => actionNote("Couldn’t open " + kind));
};

function clipKind(item) {
  if (item.path) return "Files";
  if (item.preview) return "Images";
  const text = item.text.trim();
  if (/^https?:\/\/\S+$/i.test(text)) return "Links";
  if (/^#(?:[\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i.test(text)) return "Colors";
  if (/^(?:const |let |function |import |def |fn |class |SELECT |<\w+|\{\s*")|=>|;\s*$/im.test(text)) return "Code";
  return "Text";
}

function selectFilter(name) {
  filter = name;
  lastItems = null;
  shelf.scrollLeft = 0;
  clipMenu.hidden = true;
  renderShelf(mode());
}
function resetShelf() {
  clipSearch.value = "";
  selectFilter("All");
  filters.scrollLeft = 0;
}
function renderShelf(m) {
  if (m !== "clip") {
    if (document.activeElement === clipSearch) clipSearch.blur();
    clipMenu.hidden = true;
    if (filter === "Private") { filter = "All"; lastItems = null; clipSearch.value = ""; }
    return;
  }
  const query = clipSearch.value.trim().toLowerCase();
  $(".clip-hint").textContent = state.dragging ? "Release to park files here" :
    !state.settings.clipboard_history ? "History is off · You can still park files" :
    filter === "Private" ? "Hidden from All · Not locked or encrypted" :
    "Click to copy  ·  Drag files out to copy them  ·  Right-click for more";
  if (lastItems === state.clips && lastQuery === query) return;
  clipMenu.hidden = true;
  lastItems = state.clips;
  lastQuery = query;
  const items = state.clips.filter(i => [i.text, i.path, i.category].join(" ").toLowerCase().includes(query));
  const matches = name => items.filter(i => {
    if (i.category === "Private") return name === "Private";
    return name === "All" || (name === "Pinned" && i.pinned) || clipKind(i) === name || i.category === name;
  });
  filters.innerHTML = kinds.map(name =>
    `<button aria-pressed="${filter === name}">${name} <span>${matches(name).length}</span></button>`
  ).join("");
  filters.onscroll();
  const visible = matches(filter);
  shelf.replaceChildren();
  for (const i of visible) {
    const kind = clipKind(i);
    const card = document.createElement("article");
    card.dataset.id = i.id;
    const icon = {Text:"Aa", Files:"FILE", Images:"IMG", Code:"</>", Links:"URL", Colors:"●"}[kind];
    card.innerHTML = `<button class="copy-card"><small>${icon} &nbsp;${kind}${i.pinned ? " · Pinned" : ""}</small>
      <span></span><small></small></button><button class="item-more" aria-label="More actions">•••</button>`;
    const content = card.querySelector("span");
    if (i.preview) {
      const img = new Image();
      img.src = i.preview;
      img.alt = i.text;
      content.append(img);
    } else content.textContent = i.text;
    if (kind === "Colors") content.style.borderLeft = "24px solid " + i.text.trim();
    card.querySelector("small:last-child").textContent = i.category || (i.path ? "Drag to copy" :
      i.preview ? i.text : i.text.length + " characters");
    card.classList.toggle("file", !!i.path);
    shelf.append(card);
  }
  if (!visible.length) shelf.innerHTML = query || filter !== "All" ?
    '<div class="empty-shelf">No matching clips</div>' :
    '<div class="empty-shelf"><b>Drop files here</b>Drag them out to another folder when you’re ready.</div>';
}
for (const row of [filters, shelf]) row.addEventListener("wheel", e => {
  if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) { e.preventDefault(); row.scrollLeft += e.deltaY; }
}, {passive:false});
const nextFilter = document.querySelector(".filter-next");
filters.onscroll = () => {
  const end = filters.scrollLeft + filters.clientWidth >= filters.scrollWidth - 2;
  nextFilter.textContent = end ? "‹" : "›";
  nextFilter.ariaLabel = end ? "First categories" : "More categories";
};
nextFilter.onclick = () => filters.scrollTo({
  left: nextFilter.textContent === "‹" ? 0 : filters.scrollLeft + 320, behavior:"smooth"
});
filters.onclick = e => {
  const b = e.target.closest("button");
  if (b) selectFilter(b.firstChild.textContent.trim());
};
clipSearch.oninput = () => renderShelf(mode());

async function parkFiles(paths) {
  resetShelf();
  state.doneUntil = Date.now() + 2200;
  render();
  try {
    await invoke("clip_park", {paths});
    actionNote(paths.length === 1 ? "File parked" : paths.length + " files parked");
  } catch (err) { actionNote(String(err)); }
}

function itemAt(e) {
  const id = Number(e.target.closest("article")?.dataset.id);
  return state.clips.find(i => i.id === id);
}
function showActions(item, details = false) {
  clipMenu.hidden = false;
  clipMenu.dataset.id = item.id;
  const actions = details ? ["Back", "Copy"] :
    ["Copy", item.pinned ? "Unpin" : "Pin", "Details", "Remove", ...groups];
  clipMenu.innerHTML = details ? "<pre></pre>" : "";
  if (details) clipMenu.firstChild.textContent = item.path || item.text;
  for (const label of actions) {
    const b = document.createElement("button");
    b.textContent = label;
    b.classList.toggle("selected", label === item.category);
    clipMenu.append(b);
  }
}
async function copyClip(item) {
  try { await invoke("clip_copy", {id:item.id}); actionNote("Copied"); }
  catch (err) { actionNote(String(err)); }
}
clipMenu.onclick = e => {
  if (!e.target.matches("button")) return;
  const id = Number(clipMenu.dataset.id);
  const item = state.clips.find(i => i.id === id);
  clipMenu.hidden = true;
  if (!item) return;
  const label = e.target.textContent;
  if (label === "Copy") return copyClip(item);
  if (label === "Details" || label === "Back") return showActions(item, label === "Details");
  if (label === "Remove") return invoke("clip_forget", {id});
  const action = groups.includes(label) ? (item.category === label ? "" : label) : "pin";
  invoke("clip_edit", {id,action}).catch(err => actionNote(String(err)));
};
document.addEventListener("pointerdown", e => {
  if (!clipMenu.contains(e.target)) clipMenu.hidden = true;
});
shelf.oncontextmenu = e => {
  e.preventDefault();
  e.stopPropagation();
  const item = itemAt(e);
  if (item) showActions(item);
};
shelf.onclick = e => {
  const item = itemAt(e);
  if (!item || Date.now() - state.dropAt < 450 || draggingOut) return;
  if (e.target.closest(".item-more")) showActions(item);
  else copyClip(item);
};
document.querySelector(".clips-clear").onclick = e => {
  const btn = e.currentTarget;
  if (clearTimer) {
    clearTimeout(clearTimer);
    clearTimer = null;
    btn.textContent = "Clear unpinned";
    invoke("clip_forget", {id:null});
  } else {
    btn.textContent = "Clear all unpinned?";
    clearTimer = setTimeout(() => { clearTimer = null; btn.textContent = "Clear unpinned"; }, 2500);
  }
};

// WebView2 native drops are enabled, so start an OLE drag from pointer movement.
let gesture;
shelf.onpointerdown = e => {
  const item = itemAt(e);
  if (e.button !== 0 || !item?.path || e.target.closest(".item-more")) return;
  gesture = {x:e.clientX, y:e.clientY, id:item.id};
  e.target.setPointerCapture(e.pointerId);
};
shelf.onpointerup = shelf.onpointercancel = () => gesture = null;
shelf.onpointermove = async e => {
  if (!gesture || !(e.buttons & 1) || Math.hypot(e.clientX-gesture.x, e.clientY-gesture.y)<5) return;
  const {id} = gesture;
  gesture = null;
  draggingOut = true;
  e.target.releasePointerCapture(e.pointerId);
  try { await invoke("clip_drag", {id}); }
  catch { actionNote("Couldn’t drag · Check the original file"); }
  finally { draggingOut = false; state.dropAt = Date.now(); }
};

// A deliberate hover opens the grid. Launching an app always takes a click.
const quickTab = document.querySelector('[data-tab="quick"]');
let quickDelay;
quickTab.onpointerenter = () => {
  quickDelay = setTimeout(() => {
    if (state.hovering && !state.dragging && !state.typing && !state.approvals.length && !stayOpen()) quickTab.click();
  }, 240);
};
quickTab.onpointerleave = quickTab.onclick = () => clearTimeout(quickDelay);
