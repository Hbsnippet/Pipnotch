// Every tool of the "Convert" tab, in one list. Used by the notch (main.js)
// and the settings page (settings.js), so both always agree.
// The ids must match `run_tool` in src-tauri/src/pdf.rs.
//   takes: "img"  = one or more pictures
//          "pdf"  = exactly one PDF
//          "pdfs" = two or more PDFs
//   icon:  SVG path(s), drawn filled in a 24x24 box.
const TOOLS = [
  { id: "images", label: "Images → PDF", takes: "img", busy: "Making PDF…",
    title: "Turn pictures into one PDF",
    icon: '<path d="M4 5h16v14H4zM6 17l4-5 3 3 2-2 3 4z" fill-rule="evenodd"/><circle cx="16" cy="9" r="1.6"/>' },
  { id: "merge", label: "Merge", takes: "pdfs", busy: "Merging…",
    title: "Join several PDFs into one",
    icon: '<path d="M4 3h8v8H4zM12 13h8v8h-8zM15 4h5v5h-2V7.4l-3.3 3.3-1.4-1.4L16.6 6H15zM9 20H4v-5h2v1.6l3.3-3.3 1.4 1.4L7.4 18H9z"/>' },
  { id: "split", label: "Split", takes: "pdf", busy: "Splitting…",
    title: "One PDF per page",
    icon: '<path d="M3 4h7v16H3zM14 4h7v16h-7zM11.2 2h1.6v20h-1.6z"/>' },
  { id: "compress", label: "Compress", takes: "pdf", busy: "Compressing…",
    title: "Make a PDF smaller",
    icon: '<path d="M11 2h2v6l2.3-2.3 1.4 1.4L12 11.8 7.3 7.1l1.4-1.4L11 8zM11 22v-6l-2.3 2.3-1.4-1.4L12 12.2l4.7 4.7-1.4 1.4L13 16v6zM3 11.3h18v1.4H3z"/>' },
  { id: "rotate", label: "Rotate", takes: "pdf", busy: "Rotating…",
    title: "Turn every page 90° clockwise",
    icon: '<path d="M12 4a8 8 0 1 0 8 8h-2a6 6 0 1 1-6-6v3l4.5-4L12 1z"/>' },
  { id: "pdf-images", label: "PDF → Images", takes: "pdf", busy: "Saving pictures from",
    title: "Save the pictures inside a PDF (scans become one picture per page)",
    icon: '<path d="M3 3h12v5h-2V5H5v11h4v2H3z"/><path d="M10 10h11v11H10zM12 19h7l-2.3-3-1.7 2-1.3-1.4z" fill-rule="evenodd"/>' },
  { id: "to-jpg", label: "To JPG", takes: "img", busy: "Converting…",
    title: "Save pictures as JPG",
    icon: '<path d="M7 3 2.5 7.5 7 12V9h12V6H7zM17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "to-png", label: "To PNG", takes: "img", busy: "Converting…",
    title: "Save pictures as PNG (no quality loss)",
    icon: '<path d="M7 3 2.5 7.5 7 12V9h12V6H7zM17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "to-webp", label: "To WebP", takes: "img", busy: "Converting…",
    title: "Save pictures as WebP (no quality loss)",
    icon: '<path d="M7 3 2.5 7.5 7 12V9h12V6H7zM17 12v3H5v3h12v3l4.5-4.5z"/>' },
  { id: "resize-50", label: "Resize 50%", takes: "img", busy: "Resizing…",
    title: "Half the width and height",
    icon: '<path d="M3 3h7v2H6.4l4.3 4.3-1.4 1.4L5 6.4V10H3zM21 21h-7v-2h3.6l-4.3-4.3 1.4-1.4 4.3 4.3V14h2z"/>' },
  { id: "resize-25", label: "Resize 25%", takes: "img", busy: "Resizing…",
    title: "A quarter of the width and height",
    icon: '<path d="M3 3h7v2H6.4l4.3 4.3-1.4 1.4L5 6.4V10H3zM21 21h-7v-2h3.6l-4.3-4.3 1.4-1.4 4.3 4.3V14h2z"/>' },
  { id: "resize-1280", label: "Max 1280 px", takes: "img", busy: "Resizing…",
    title: "At most 1280 pixels wide (good for email and chat)",
    icon: '<path d="M2 11h20v2H2zM6 7l-4 5 4 5zM18 7l4 5-4 5z"/>' },
  { id: "shrink-img", label: "Shrink image", takes: "img", busy: "Shrinking…",
    title: "Smaller picture files (JPG, quality 70)",
    icon: '<path d="M4 4h16v16H4zM6 18h12l-4-5-3 3.5-2-2z" fill-rule="evenodd"/><path d="M15 5h2v3.2l1.3-1.3 1.4 1.4L16 12 12.3 8.3l1.4-1.4L15 8.2z"/>' },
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
