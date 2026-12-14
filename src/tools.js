// Every tool of the "Convert" tab, in one list. Used by the notch (main.js)
// and the settings page (settings.js), so both always agree.
// The ids must match `run_tool` in src-tauri/src/pdf.rs.
//   takes: "img"  = one or more pictures
//          "pdf"  = exactly one PDF
//          "pdfs" = two or more PDFs
//   icon:  SVG path(s), drawn filled in a 24x24 box. Parts have i-* classes so the
//          notch can animate them on hover (styles.css "Tool icon micro-animations").
//          A part with opacity="0" is the "after" picture: only shown on hover.
const TOOLS = [
  { id: "images", label: "Images → PDF", takes: "img", busy: "Making PDF…",
    title: "Turn pictures into one PDF",
    icon: '<g class="i-pic"><path d="M3 5h16v14H3zM5 17l4-5 3 3 2-2 3 4z" fill-rule="evenodd"/><circle cx="15" cy="9" r="1.6"/></g><g class="i-doc" opacity="0"><path d="M5 2h9l5 5v15H5zM7 4v16h10V8h-4V4z" fill-rule="evenodd"/><path class="i-ln" d="M9 11.5h6v1.6H9z"/><path class="i-ln i-ln2" d="M9 15h4v1.6H9z"/></g>' },
  { id: "merge", label: "Merge", takes: "pdfs", busy: "Merging…",
    title: "Join several PDFs into one",
    icon: '<path class="i-l" d="M1 4h6.5L10 6.5V20H1z"/><path class="i-r" d="M14 4h6.5L23 6.5V20h-9z"/><path class="i-plus" d="M11.4 10h1.2v1.4H14v1.2h-1.4V14h-1.2v-1.4H10v-1.2h1.4z"/>' },
  { id: "split", label: "Split", takes: "pdf", busy: "Splitting…",
    title: "One PDF per page",
    icon: '<path class="i-l" d="M4 4h7.2v16H4z"/><path class="i-r" d="M12.8 4H20v16h-7.2z"/>' },
  { id: "compress", label: "Compress", takes: "pdf", busy: "Compressing…",
    title: "Make a PDF smaller",
    icon: '<path class="i-at" d="M8 1l4 3 4-3v2l-4 3-4-3z"/><path class="i-pg" d="M6 8h9l3 3v5H6z"/><path class="i-ab" d="M8 23l4-3 4 3v-2l-4-3-4 3z"/>' },
  { id: "rotate", label: "Rotate", takes: "pdf", busy: "Rotating…",
    title: "Turn every page 90° clockwise",
    icon: '<path class="i-ring" d="M12 4a8 8 0 1 0 8 8h-2a6 6 0 1 1-6-6v3l4.5-4L12 1z"/><path class="i-pg" d="M10 9.5h4v5h-4z"/>' },
  { id: "pdf-images", label: "PDF → Images", takes: "pdf", busy: "Saving pictures from",
    title: "Save the pictures inside a PDF (scans become one picture per page)",
    icon: '<g class="i-doc"><path d="M5 2h9l5 5v15H5zM7 4v16h10V8h-4V4z" fill-rule="evenodd"/><path class="i-ln" d="M9 11.5h6v1.6H9z"/><path class="i-ln i-ln2" d="M9 15h4v1.6H9z"/></g><g class="i-pic" opacity="0"><path d="M3 5h16v14H3zM5 17l4-5 3 3 2-2 3 4z" fill-rule="evenodd"/><circle cx="15" cy="9" r="1.6"/></g>' },
  { id: "to-jpg", label: "To JPG", takes: "img", busy: "Converting…",
    title: "Save pictures as JPG",
    icon: '<path class="i-a1" d="M7 3 2.5 7.5 7 12V9h12V6H7z"/><path class="i-a2" d="M17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "to-png", label: "To PNG", takes: "img", busy: "Converting…",
    title: "Save pictures as PNG (no quality loss)",
    icon: '<path class="i-a1" d="M7 3 2.5 7.5 7 12V9h12V6H7z"/><path class="i-a2" d="M17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "to-webp", label: "To WebP", takes: "img", busy: "Converting…",
    title: "Save pictures as WebP (no quality loss)",
    icon: '<path class="i-a1" d="M7 3 2.5 7.5 7 12V9h12V6H7z"/><path class="i-a2" d="M17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "resize-50", label: "Resize 50%", takes: "img", busy: "Resizing…",
    title: "Half the width and height",
    icon: '<path class="i-a1" d="M10 10H3V8h3.6L2.3 3.7l1.4-1.4L8 6.6V3h2z"/><path class="i-a2" d="M14 14h7v2h-3.6l4.3 4.3-1.4 1.4-4.3-4.3V21h-2z"/>' },
  { id: "resize-25", label: "Resize 25%", takes: "img", busy: "Resizing…",
    title: "A quarter of the width and height",
    icon: '<path class="i-a1" d="M10 10H3V8h3.6L2.3 3.7l1.4-1.4L8 6.6V3h2z"/><path class="i-a2" d="M14 14h7v2h-3.6l4.3 4.3-1.4 1.4-4.3-4.3V21h-2z"/>' },
  { id: "resize-1280", label: "Max 1280 px", takes: "img", busy: "Resizing…",
    title: "At most 1280 pixels wide (good for email and chat)",
    icon: '<path d="M5 11h14v2H5z"/><path class="i-a1" d="M6 7l-4 5 4 5z"/><path class="i-a2" d="M18 7l4 5-4 5z"/>' },
  { id: "shrink-img", label: "Shrink image", takes: "img", busy: "Shrinking…",
    title: "Smaller picture files (JPG, quality 70)",
    icon: '<path class="i-pic" d="M4 4h16v16H4zM6 18h12l-4-5-3 3.5-2-2z" fill-rule="evenodd"/><path class="i-a1" d="M15 5h2v3.2l1.3-1.3 1.4 1.4L16 12 12.3 8.3l1.4-1.4L15 8.2z"/>' },
];

// Shown in the notch until the owner picks others in Settings.
const DEFAULT_NOTCH_TOOLS = ["images", "merge", "compress", "rotate"];
const NOTCH_TOOL_COUNT = 4;

// The 4 tools for the notch: the saved choice (unknown ids dropped), topped
// up from the defaults and then the list order if fewer than 4 were picked.
function notchTools(saved) {
  const known = new Set(TOOLS.map((t) => t.id));
  const ids = [...new Set((saved || []).filter((id) => known.has(id)))];
  for (const id of [...DEFAULT_NOTCH_TOOLS, ...TOOLS.map((t) => t.id)]) {
    if (ids.length >= NOTCH_TOOL_COUNT) break;
    if (!ids.includes(id)) ids.push(id);
  }
  return ids.slice(0, NOTCH_TOOL_COUNT);
}
