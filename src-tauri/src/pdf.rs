//! File converter: the "Convert" tab of the notch (PDF + picture tools).
//!
//! Everything runs on your PC, in pure Rust (no uploads, no extra programs).
//! Tool ids (the same ids are listed for the UI in src/tools.js).
//!
//! PDF tools:
//!   - images     -> PDF    (JPG, PNG, WebP, BMP, GIF, TIFF; one page per image)
//!   - merge      -> PDF    (two or more PDFs, in the order you picked them)
//!   - split      -> PDFs   (one file per page, in a new folder)
//!   - compress   -> PDF    (shrinks big pictures inside the PDF)
//!   - rotate     -> PDF    (every page 90° clockwise)
//!   - pdf-images -> pictures (copies the pictures stored inside a PDF into a folder)
//!
//! Picture tools (one or more pictures; one result per picture):
//!   - to-jpg / to-png / to-webp   change the file type
//!   - resize-50 / resize-25       half / quarter width and height
//!   - resize-1280                 at most 1280 px wide
//!   - shrink-img                  smaller file: JPEG quality 70
//!
//! Why "pdf-images" doesn't draw whole pages: turning a page (text, shapes,
//! fonts) into a picture needs a full PDF drawing engine, which is huge and
//! not in pure Rust. Scanned PDFs are just pictures, so for those this gives
//! you the pages. (Later idea: Windows has a built-in page renderer,
//! Windows.Data.Pdf, that could draw real pages.)
//!
//! Results are saved next to the first input file, with a suffix like
//! "-compressed", and never overwrite an existing file.
//!
//! The frontend calls three commands:
//!   pdf_pick(tool)        -> opens a Windows file picker, returns the paths
//!   pdf_run(tool, paths)  -> does the work, returns a short summary
//!   pdf_reveal(path)      -> opens Explorer with the result selected

use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use image::{DynamicImage, ImageDecoder, ImageReader};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

/// Paths this session produced. `pdf_reveal` only opens these, so the page
/// can't ask Explorer to open random places.
#[derive(Default)]
pub struct Outputs(Mutex<HashSet<PathBuf>>);

/// Let `pdf_reveal` show this file too (screenshots, phone uploads use it).
pub fn allow_reveal(app: &AppHandle, path: &Path) {
    if let Some(outputs) = app.try_state::<Outputs>() {
        outputs.0.lock().unwrap().insert(path.to_path_buf());
    }
}

/// What the frontend shows when a job finishes.
#[derive(serde::Serialize)]
pub struct JobResult {
    /// One line, e.g. "Saved report-compressed.pdf".
    pub message: String,
    /// Extra info, e.g. "2.1 MB → 640 KB". May be empty.
    pub detail: String,
    /// File or folder to show in Explorer. Empty if nothing was written.
    pub output: String,
}

type Res<T> = Result<T, String>;

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Open the file picker with the right filter for the tool.
/// Returns an empty list if the user cancelled.
#[tauri::command]
pub async fn pdf_pick(tool: String, app: AppHandle) -> Res<Vec<String>> {
    let (label, exts, many): (&str, &[&str], bool) = match tool.as_str() {
        "images" => ("Images", IMAGE_EXTS, true),
        t if is_image_tool(t) => ("Images", IMAGE_EXTS, true),
        "merge" => ("PDF files", &["pdf"], true),
        _ => ("PDF file", &["pdf"], false),
    };
    // The picker blocks until closed, so keep it off the async threads.
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file().add_filter(label, exts);
        let picked = if many {
            dialog.blocking_pick_files().unwrap_or_default()
        } else {
            dialog.blocking_pick_file().into_iter().collect()
        };
        picked
            .into_iter()
            .filter_map(|p| p.into_path().ok())
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

/// Run one tool on the given files. Slow work runs on a background thread so
/// the notch keeps animating.
#[tauri::command]
pub async fn pdf_run(tool: String, paths: Vec<String>, app: AppHandle) -> Res<JobResult> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let result = tauri::async_runtime::spawn_blocking(move || run_tool(&tool, &paths))
        .await
        .map_err(|e| e.to_string())??;
    if !result.output.is_empty() {
        if let Some(outputs) = app.try_state::<Outputs>() {
            outputs.0.lock().unwrap().insert(PathBuf::from(&result.output));
        }
    }
    Ok(result)
}

/// Show a result in Explorer (the file selected, or the folder opened).
#[tauri::command]
pub fn pdf_reveal(path: String, app: AppHandle) -> Res<()> {
    let path = PathBuf::from(path);
    let allowed = app
        .try_state::<Outputs>()
        .map(|o| o.0.lock().unwrap().contains(&path))
        .unwrap_or(false);
    if !allowed {
        return Err("Not a file Notchy made".into());
    }
    reveal(&path).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn reveal(path: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    // `explorer /select,"C:\path\file.pdf"` opens the folder with the file
    // highlighted. raw_arg keeps Windows' odd quoting rules happy.
    let arg = if path.is_dir() {
        format!("\"{}\"", path.display())
    } else {
        format!("/select,\"{}\"", path.display())
    };
    std::process::Command::new("explorer").raw_arg(arg).spawn()?;
    Ok(())
}

#[cfg(not(windows))]
fn reveal(path: &Path) -> std::io::Result<()> {
    let dir = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    std::process::Command::new("xdg-open").arg(dir).spawn()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// The tools
// ---------------------------------------------------------------------------

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "gif", "tif", "tiff"];

/// Safety cap when unpacking streams inside a PDF (protects against "zip bomb" PDFs).
const MAX_STREAM: usize = 256 * 1024 * 1024;

pub fn run_tool(tool: &str, paths: &[PathBuf]) -> Res<JobResult> {
    let first = paths.first().ok_or("No files given")?;
    match tool {
        "images" => images_to_pdf(paths),
        "merge" => {
            if paths.len() < 2 {
                return Err("Pick at least 2 PDFs to merge".into());
            }
            merge(paths)
        }
        "split" => split(first),
        "compress" => compress(first),
        "rotate" => rotate(first),
        "pdf-images" => pdf_images(first),
        "to-jpg" => convert(paths, image::ImageFormat::Jpeg),
        "to-png" => convert(paths, image::ImageFormat::Png),
        "to-webp" => convert(paths, image::ImageFormat::WebP),
        "resize-50" => resize(paths, Shrink::Percent(50)),
        "resize-25" => resize(paths, Shrink::Percent(25)),
        "resize-1280" => resize(paths, Shrink::MaxWidth(1280)),
        "shrink-img" => shrink_images(paths),
        _ => Err(format!("Unknown tool: {tool}")),
    }
}

/// Tools that take pictures in and give pictures out.
fn is_image_tool(tool: &str) -> bool {
    tool.starts_with("to-") || tool.starts_with("resize-") || tool == "shrink-img"
}

/// Every picture becomes one page. The page is A4 (portrait or landscape to
/// match the picture) and the picture is scaled to fill it.
fn images_to_pdf(paths: &[PathBuf]) -> Res<JobResult> {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();

    for path in paths {
        let name = file_name(path);
        let bytes = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
        let xobject = image_xobject(&bytes).map_err(|e| format!("{name}: {e}"))?;
        let (w, h) = (
            xobject.dict.get(b"Width").and_then(Object::as_i64).unwrap_or(1) as f64,
            xobject.dict.get(b"Height").and_then(Object::as_i64).unwrap_or(1) as f64,
        );
        let image_id = doc.add_object(xobject);

        // A4 in points (1/72 inch), turned to match the picture.
        let (pw, ph) = if w > h { (842.0, 595.0) } else { (595.0, 842.0) };
        let scale = (pw / w).min(ph / h);
        let (dw, dh) = (w * scale, h * scale);
        let (dx, dy) = ((pw - dw) / 2.0, (ph - dh) / 2.0);
        // "Draw image Im0 at (dx,dy), size dw x dh".
        let ops = format!("q {dw:.2} 0 0 {dh:.2} {dx:.2} {dy:.2} cm /Im0 Do Q");
        let content_id = doc.add_object(Stream::new(dictionary! {}, ops.into_bytes()));

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(pw), Object::Real(ph)],
            "Contents" => content_id,
            "Resources" => dictionary! { "XObject" => dictionary! { "Im0" => image_id } },
        });
        kids.push(Object::Reference(page_id));
    }

    finish_page_tree(&mut doc, pages_id, kids);
    let out = unique_path(first_dir(paths), &stem(&paths[0]), "-images", "pdf");
    save(&mut doc, &out)?;
    let n = paths.len();
    Ok(done(&out, format!("{n} image{} → {} pages", plural(n), n)))
}

/// Turn image file bytes into a PDF image object.
/// JPEGs are copied as-is when possible (no quality loss, small file).
/// Everything else is stored losslessly (zlib), flattened onto white.
fn image_xobject(bytes: &[u8]) -> Res<Stream> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let is_jpeg = reader.format() == Some(image::ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().map_err(|_| "Not an image Notchy can read")?;
    // Phone photos are often stored sideways with an "orientation" tag.
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let (w, h) = decoder.dimensions();

    if is_jpeg && orientation == image::metadata::Orientation::NoTransforms {
        if let Some(components) = jpeg_components(bytes) {
            if components == 1 || components == 3 {
                return Ok(jpeg_stream(bytes.to_vec(), w, h, components == 1));
            }
        }
    }

    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    img.apply_orientation(orientation);
    if is_jpeg {
        // Rotated photo: re-encode at high quality.
        let gray = !img.color().has_color();
        let jpeg = encode_jpeg(&img, gray, 92)?;
        return Ok(jpeg_stream(jpeg, img.width(), img.height(), gray));
    }
    let rgb = flatten_on_white(&img);
    let mut stream = Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => rgb.width() as i64,
            "Height" => rgb.height() as i64,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
        },
        rgb.into_raw(),
    );
    let _ = stream.compress();
    Ok(stream)
}

/// Join PDFs in the given order.
fn merge(paths: &[PathBuf]) -> Res<JobResult> {
    let mut parts = Vec::new();
    for path in paths {
        parts.push((load(path)?, None));
    }
    let mut doc = assemble(parts)?;
    let pages = doc.get_pages().len();
    let out = unique_path(first_dir(paths), &stem(&paths[0]), "-merged", "pdf");
    save(&mut doc, &out)?;
    let n = paths.len();
    Ok(done(&out, format!("{n} PDFs → {pages} pages")))
}

/// One PDF per page, saved in a new folder "<name>-pages".
fn split(path: &Path) -> Res<JobResult> {
    let doc = load(path)?;
    let count = doc.get_pages().len() as u32;
    if count < 2 {
        return Err("This PDF has only 1 page".into());
    }
    let folder = unique_path(first_dir(&[path.to_path_buf()]), &stem(path), "-pages", "");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let name = stem(path);
    let digits = count.to_string().len();
    for n in 1..=count {
        let mut one = assemble(vec![(doc.clone(), Some(vec![n]))])?;
        let file = folder.join(format!("{name}-{n:0digits$}.pdf"));
        save(&mut one, &file)?;
    }
    let folder_name = file_name(&folder);
    Ok(JobResult {
        message: format!("Split into {count} files"),
        detail: format!("in {folder_name}"),
        output: folder.to_string_lossy().into_owned(),
    })
}

/// Make the PDF smaller: re-save big pictures as JPEG (quality 65, at most
/// 2000 px on the long side), zip any unzipped data, drop unused objects.
fn compress(path: &Path) -> Res<JobResult> {
    let before = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    let mut doc = load(path)?;

    // Soft masks (transparency) are images too, but turning them into JPEG
    // makes ugly edges, so leave them alone.
    let mut masks = HashSet::new();
    for obj in doc.objects.values() {
        if let Ok(stream) = obj.as_stream() {
            if let Ok(Object::Reference(id)) = stream.dict.get(b"SMask") {
                masks.insert(*id);
            }
        }
    }
    let ids: Vec<ObjectId> = doc.objects.keys().copied().filter(|id| !masks.contains(id)).collect();
    for id in ids {
        let colors = match doc.objects.get(&id).and_then(|o| o.as_stream().ok()) {
            Some(s) => image_colors(&doc, s),
            None => None,
        };
        let Some(colors) = colors else { continue };
        let Some(Object::Stream(stream)) = doc.objects.get_mut(&id) else { continue };
        let _ = recompress_image(stream, colors);
    }

    doc.compress();
    doc.prune_objects();
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).map_err(|e| e.to_string())?;
    let after = bytes.len() as u64;

    if after as f64 > before as f64 * 0.97 {
        return Ok(JobResult {
            message: "Already as small as it gets".into(),
            detail: format!("{} · nothing saved", human_size(before)),
            output: String::new(),
        });
    }
    let out = unique_path(first_dir(&[path.to_path_buf()]), &stem(path), "-compressed", "pdf");
    std::fs::write(&out, bytes).map_err(|e| e.to_string())?;
    let pct = 100 - after * 100 / before.max(1);
    Ok(done(&out, format!("{} → {} (−{pct}%)", human_size(before), human_size(after))))
}

/// Turn every page 90° clockwise.
fn rotate(path: &Path) -> Res<JobResult> {
    let mut doc = load(path)?;
    let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for id in &pages {
        let current = inherited(&doc, *id, b"Rotate")
            .and_then(|o| o.as_i64().ok())
            .unwrap_or(0);
        if let Ok(page) = doc.get_dictionary_mut(*id) {
            page.set("Rotate", (current + 90).rem_euclid(360));
        }
    }
    let out = unique_path(first_dir(&[path.to_path_buf()]), &stem(path), "-rotated", "pdf");
    save(&mut doc, &out)?;
    let n = pages.len();
    Ok(done(&out, format!("{n} page{} turned 90°", plural(n))))
}

// ---------------------------------------------------------------------------
// Picture tools
// ---------------------------------------------------------------------------

/// Copy the pictures stored inside a PDF into a new folder "<name>-images".
/// JPEG pictures are copied byte for byte (no quality loss); others become PNG.
fn pdf_images(path: &Path) -> Res<JobResult> {
    let doc = load(path)?;
    // Walk the pages in order so the pictures come out in reading order.
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for page_id in doc.get_pages().into_values() {
        let Some(Object::Dictionary(res)) = inherited(&doc, page_id, b"Resources") else { continue };
        let xobjects = match res.get(b"XObject") {
            Ok(Object::Reference(r)) => doc.get_dictionary(*r).ok(),
            Ok(Object::Dictionary(d)) => Some(d),
            _ => None,
        };
        for (_, obj) in xobjects.into_iter().flat_map(|d| d.iter()) {
            if let Object::Reference(id) = obj {
                if seen.insert(*id) {
                    ids.push(*id);
                }
            }
        }
    }

    // (bytes, extension) for each picture we can save.
    let mut pictures = Vec::new();
    for id in ids {
        let Ok(stream) = doc.get_object(id).and_then(Object::as_stream) else { continue };
        if let Some(picture) = picture_bytes(&doc, stream) {
            pictures.push(picture);
        }
    }
    if pictures.is_empty() {
        return Err("No pictures inside this PDF (text pages can't become pictures offline)".into());
    }

    let folder = unique_path(first_dir(&[path.to_path_buf()]), &stem(path), "-images", "");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let name = stem(path);
    let digits = pictures.len().to_string().len().max(2);
    for (i, (bytes, ext)) in pictures.iter().enumerate() {
        let file = folder.join(format!("{name}-{:0digits$}.{ext}", i + 1));
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    }
    let n = pictures.len();
    Ok(JobResult {
        message: format!("Saved {n} picture{}", plural(n)),
        detail: format!("in {}", file_name(&folder)),
        output: folder.to_string_lossy().into_owned(),
    })
}

/// One PDF picture as file bytes + extension, or None if it's not a picture
/// we understand (or too tiny to matter, like a 1 px line).
fn picture_bytes(doc: &Document, s: &Stream) -> Option<(Vec<u8>, &'static str)> {
    if s.dict.get(b"Subtype").and_then(Object::as_name).ok()? != b"Image" {
        return None;
    }
    let w = s.dict.get(b"Width").and_then(Object::as_i64).ok()? as u32;
    let h = s.dict.get(b"Height").and_then(Object::as_i64).ok()? as u32;
    if w < 16 || h < 16 {
        return None;
    }
    let filters: Vec<Vec<u8>> = s.filters().ok().unwrap_or_default().into_iter().map(|f| f.to_vec()).collect();
    if filters.len() == 1 && filters[0] == b"DCTDecode" {
        // Already a JPEG file inside the PDF.
        return Some((s.content.clone(), "jpg"));
    }
    let colors = image_colors(doc, s)?;
    let raw = if filters.is_empty() {
        s.content.clone()
    } else {
        s.decompressed_content_with_limit(MAX_STREAM).ok()?
    };
    let need = (w as usize) * (h as usize) * colors as usize;
    let raw = raw.get(..need)?.to_vec();
    let img = if colors == 3 {
        DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, raw)?)
    } else {
        DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, raw)?)
    };
    let bytes = encode_image(&img, image::ImageFormat::Png, 0).ok()?;
    Some((bytes, "png"))
}

/// Change the file type of each picture (to JPG, PNG or WebP).
fn convert(paths: &[PathBuf], to: image::ImageFormat) -> Res<JobResult> {
    let name = format_name(to);
    for_each_picture(paths, &format!("is already {name}"), |img, from| {
        if from == to {
            return Ok(None);
        }
        Ok(Some((img, to, "")))
    })
}

#[derive(Clone, Copy)]
enum Shrink {
    /// Width and height times n/100.
    Percent(u32),
    /// At most this many pixels wide (taller pictures keep their shape).
    MaxWidth(u32),
}

/// Make each picture smaller in pixels. Keeps the file type when it can.
fn resize(paths: &[PathBuf], how: Shrink) -> Res<JobResult> {
    let suffix = match how {
        Shrink::Percent(50) => "-half".to_string(),
        Shrink::Percent(25) => "-quarter".to_string(),
        Shrink::Percent(p) => format!("-{p}pct"),
        Shrink::MaxWidth(w) => format!("-{w}px"),
    };
    let skip = match how {
        Shrink::MaxWidth(w) => format!("is already {w} px wide or less"),
        Shrink::Percent(_) => "is too small to shrink".to_string(),
    };
    for_each_picture(paths, &skip, |img, from| {
        let (w, h) = (img.width(), img.height());
        let (nw, nh) = match how {
            Shrink::Percent(p) => (w * p / 100, h * p / 100),
            Shrink::MaxWidth(max) if w > max => (max, (h as u64 * max as u64 / w as u64) as u32),
            Shrink::MaxWidth(_) => (0, 0),
        };
        if nw == 0 || nh == 0 {
            return Ok(None);
        }
        let small = img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3);
        Ok(Some((small, keepable(from), suffix.as_str())))
    })
}

/// Smaller files: save as JPEG at quality 70. Skips pictures that wouldn't
/// get smaller. See-through parts become white (JPEG has no transparency).
fn shrink_images(paths: &[PathBuf]) -> Res<JobResult> {
    for_each_picture(paths, "is already small", |img, _| {
        Ok(Some((img, image::ImageFormat::Jpeg, "-small")))
    })
}

/// What a picture tool returns for one picture: the new picture, its file
/// type and the name suffix. None = skip this picture.
type Step<'a> = Option<(DynamicImage, image::ImageFormat, &'a str)>;

/// Shared loop for the picture tools: read each picture, let `step` change
/// it, save it next to the original (never overwriting), and sum up.
/// `skip_why` finishes "photo.png ..." when a picture is skipped.
fn for_each_picture<'a>(
    paths: &[PathBuf],
    skip_why: &str,
    step: impl Fn(DynamicImage, image::ImageFormat) -> Res<Step<'a>>,
) -> Res<JobResult> {
    let mut outputs = Vec::new();
    let (mut before, mut after) = (0u64, 0u64);
    let mut skipped = Vec::new();
    for path in paths {
        let name = file_name(path);
        let (img, from, size) = read_picture(path).map_err(|e| format!("{name}: {e}"))?;
        let Some((img, to, suffix)) = step(img, from)? else {
            skipped.push(name);
            continue;
        };
        let quality = if suffix == "-small" { 70 } else { 90 };
        let bytes = encode_image(&img, to, quality).map_err(|e| format!("{name}: {e}"))?;
        // "Shrink" that doesn't shrink: keep the original, say so.
        if suffix == "-small" && bytes.len() as u64 >= size {
            skipped.push(name);
            continue;
        }
        let ext = to.extensions_str()[0];
        let out = unique_path(first_dir(std::slice::from_ref(path)), &stem(path), suffix, ext);
        std::fs::write(&out, &bytes).map_err(|e| format!("Couldn't save: {e}"))?;
        before += size;
        after += bytes.len() as u64;
        outputs.push((out, img.width(), img.height()));
    }

    let Some((first, w, h)) = outputs.first() else {
        return Err(match skipped.as_slice() {
            [one] => format!("{one} {skip_why}"),
            _ => format!("Nothing to do: every picture {skip_why}"),
        });
    };
    let mut detail = format!("{w}×{h} · {} → {}", human_size(before), human_size(after));
    let n = outputs.len();
    let mut result = done(first, String::new());
    if n > 1 {
        result.message = format!("Saved {n} pictures");
        detail = format!("{} → {} in total", human_size(before), human_size(after));
    }
    if !skipped.is_empty() {
        detail += &format!(" · skipped {}", skipped.len());
    }
    result.detail = detail;
    Ok(result)
}

/// Read a picture file, turned upright (phone photos), with its file type
/// and size in bytes.
fn read_picture(path: &Path) -> Res<(DynamicImage, image::ImageFormat, u64)> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let format = reader.format().ok_or("Not a picture Notchy can read")?;
    let mut decoder = reader.into_decoder().map_err(|_| "Not a picture Notchy can read")?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    img.apply_orientation(orientation);
    Ok((img, format, bytes.len() as u64))
}

/// Keep JPG/PNG/WebP as they are; other types (BMP, GIF, TIFF) become PNG.
fn keepable(f: image::ImageFormat) -> image::ImageFormat {
    use image::ImageFormat::*;
    match f {
        Jpeg | Png | WebP => f,
        _ => Png,
    }
}

fn format_name(f: image::ImageFormat) -> &'static str {
    match f {
        image::ImageFormat::Jpeg => "JPG",
        image::ImageFormat::Png => "PNG",
        image::ImageFormat::WebP => "WebP",
        _ => "that type",
    }
}

/// Picture -> file bytes. `quality` only matters for JPEG.
/// WebP is saved lossless (the only kind the pure-Rust encoder makes).
fn encode_image(img: &DynamicImage, to: image::ImageFormat, quality: u8) -> Res<Vec<u8>> {
    match to {
        image::ImageFormat::Jpeg => encode_jpeg(img, !img.color().has_color(), quality),
        image::ImageFormat::WebP => {
            let mut out = Vec::new();
            let enc = image::codecs::webp::WebPEncoder::new_lossless(&mut out);
            let r = if img.color().has_alpha() {
                img.to_rgba8().write_with_encoder(enc)
            } else {
                img.to_rgb8().write_with_encoder(enc)
            };
            r.map_err(|e| e.to_string())?;
            Ok(out)
        }
        _ => {
            let mut out = Cursor::new(Vec::new());
            img.write_to(&mut out, to).map_err(|e| e.to_string())?;
            Ok(out.into_inner())
        }
    }
}

// ---------------------------------------------------------------------------
// PDF plumbing
// ---------------------------------------------------------------------------

fn load(path: &Path) -> Res<Document> {
    let name = file_name(path);
    let doc = Document::load(path).map_err(|e| format!("{name}: can't read this PDF ({e})"))?;
    if doc.is_encrypted() {
        return Err(format!("{name} is password-protected"));
    }
    Ok(doc)
}

fn save(doc: &mut Document, out: &Path) -> Res<()> {
    doc.compress();
    doc.save(out).map(|_| ()).map_err(|e| format!("Couldn't save: {e}"))
}

/// Build one new PDF from pages of other PDFs.
/// `parts` = list of (document, which page numbers; None = all pages).
fn assemble(parts: Vec<(Document, Option<Vec<u32>>)>) -> Res<Document> {
    let mut out = Document::with_version("1.7");
    let pages_id = out.new_object_id();
    let mut kids = Vec::new();

    for (mut doc, pick) in parts {
        // Pages can inherit size/resources/rotation from their parents in the
        // page tree. We throw that tree away, so copy those onto each page.
        for page_id in doc.get_pages().into_values() {
            let mut page = doc.get_dictionary(page_id).map_err(|e| e.to_string())?.clone();
            for key in [&b"MediaBox"[..], b"CropBox", b"Resources", b"Rotate"] {
                if !page.has(key) {
                    if let Some(v) = inherited(&doc, page_id, key) {
                        page.set(key.to_vec(), v);
                    }
                }
            }
            doc.objects.insert(page_id, Object::Dictionary(page));
        }
        // Give this document's objects numbers that don't clash with ours.
        doc.renumber_objects_with(out.max_id + 1);

        let all = doc.get_pages();
        let chosen: Vec<ObjectId> = match &pick {
            Some(nums) => nums.iter().filter_map(|n| all.get(n).copied()).collect(),
            None => all.values().copied().collect(),
        };
        let chosen_set: HashSet<ObjectId> = chosen.iter().copied().collect();

        for (id, obj) in std::mem::take(&mut doc.objects) {
            match obj.type_name().unwrap_or(b"") {
                b"Catalog" | b"Pages" | b"Outlines" | b"Outline" => {}
                b"Page" => {
                    if chosen_set.contains(&id) {
                        let mut dict = obj.as_dict().map_err(|e| e.to_string())?.clone();
                        dict.set("Parent", pages_id);
                        out.objects.insert(id, Object::Dictionary(dict));
                    }
                }
                _ => {
                    out.objects.insert(id, obj);
                }
            }
        }
        kids.extend(chosen.into_iter().map(Object::Reference));
        out.max_id = out.max_id.max(doc.max_id);
    }

    if kids.is_empty() {
        return Err("No pages found".into());
    }
    finish_page_tree(&mut out, pages_id, kids);
    // Drop things only the skipped pages used.
    out.prune_objects();
    Ok(out)
}

fn finish_page_tree(doc: &mut Document, pages_id: ObjectId, kids: Vec<Object>) {
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
}

/// Look up a page attribute, walking up to parent nodes if needed.
fn inherited(doc: &Document, page_id: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current = page_id;
    for _ in 0..64 {
        let node = doc.get_dictionary(current).ok()?;
        if let Ok(v) = node.get(key) {
            return Some(match v {
                Object::Reference(r) => doc.get_object(*r).ok()?.clone(),
                other => other.clone(),
            });
        }
        current = node.get(b"Parent").and_then(Object::as_reference).ok()?;
    }
    None
}

/// If this stream is a picture we know how to shrink, return its color
/// count (1 = gray, 3 = RGB). Otherwise None.
fn image_colors(doc: &Document, s: &Stream) -> Option<u8> {
    let d = &s.dict;
    if d.get(b"Subtype").and_then(Object::as_name).ok()? != b"Image" {
        return None;
    }
    if d.get(b"BitsPerComponent").and_then(Object::as_i64).ok()? != 8
        || d.has(b"Decode")
        || d.has(b"Mask") // color-key masks break with JPEG
        || matches!(d.get(b"ImageMask"), Ok(Object::Boolean(true)))
    {
        return None;
    }
    let cs = match d.get(b"ColorSpace").ok()? {
        Object::Reference(r) => doc.get_object(*r).ok()?,
        o => o,
    };
    match cs {
        Object::Name(n) if n == b"DeviceRGB" => Some(3),
        Object::Name(n) if n == b"DeviceGray" => Some(1),
        // [/ICCBased <<... /N 3 >>]: a color-managed RGB or gray image.
        Object::Array(a) if a.first().and_then(|o| o.as_name().ok()) == Some(b"ICCBased") => {
            let profile = match a.get(1)? {
                Object::Reference(r) => doc.get_object(*r).ok()?.as_stream().ok()?,
                Object::Stream(s) => s,
                _ => return None,
            };
            match profile.dict.get(b"N").and_then(Object::as_i64).ok()? {
                3 => Some(3),
                1 => Some(1),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Re-save one picture as a smaller JPEG. Returns Some if it got smaller.
fn recompress_image(stream: &mut Stream, colors: u8) -> Option<()> {
    let filters: Vec<Vec<u8>> = stream.filters().ok()?.into_iter().map(|f| f.to_vec()).collect();
    let w = stream.dict.get(b"Width").and_then(Object::as_i64).ok()? as u32;
    let h = stream.dict.get(b"Height").and_then(Object::as_i64).ok()? as u32;
    let old_len = stream.content.len();
    // Tiny pictures (icons, logos) aren't worth it.
    if (w as u64) * (h as u64) < 250_000 || old_len < 50_000 {
        return None;
    }

    let img = match filters.as_slice() {
        [f] if f == b"DCTDecode" => image::load_from_memory_with_format(&stream.content, image::ImageFormat::Jpeg).ok()?,
        [f] if f == b"FlateDecode" => {
            let raw = stream.decompressed_content_with_limit(MAX_STREAM).ok()?;
            let need = (w as usize) * (h as usize) * colors as usize;
            if raw.len() < need {
                return None;
            }
            let raw = raw[..need].to_vec();
            if colors == 3 {
                DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, raw)?)
            } else {
                DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, raw)?)
            }
        }
        _ => return None,
    };

    let img = if img.width().max(img.height()) > 2000 {
        img.resize(2000, 2000, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let gray = colors == 1;
    let jpeg = encode_jpeg(&img, gray, 65).ok()?;
    if jpeg.len() as f64 > old_len as f64 * 0.9 {
        return None;
    }
    stream.dict.remove(b"DecodeParms");
    stream.dict.set("Filter", "DCTDecode");
    stream.dict.set("Width", img.width() as i64);
    stream.dict.set("Height", img.height() as i64);
    stream.dict.set("ColorSpace", if gray { "DeviceGray" } else { "DeviceRGB" });
    stream.set_content(jpeg);
    Some(())
}

fn jpeg_stream(bytes: Vec<u8>, w: u32, h: u32, gray: bool) -> Stream {
    Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => w as i64,
            "Height" => h as i64,
            "ColorSpace" => if gray { "DeviceGray" } else { "DeviceRGB" },
            "BitsPerComponent" => 8,
            "Filter" => "DCTDecode",
        },
        bytes,
    )
    // Already compressed; zipping it again only wastes time.
    .with_compression(false)
}

fn encode_jpeg(img: &DynamicImage, gray: bool, quality: u8) -> Res<Vec<u8>> {
    let mut out = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    let r = if gray {
        img.to_luma8().write_with_encoder(enc)
    } else {
        flatten_on_white(img).write_with_encoder(enc)
    };
    r.map_err(|e| e.to_string())?;
    Ok(out)
}

/// RGB copy of the picture, with see-through parts painted white.
fn flatten_on_white(img: &DynamicImage) -> image::RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y).0;
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])])
    })
}

/// How many color channels a JPEG has (1 gray, 3 color, 4 print/CMYK),
/// read from its header without decoding it.
fn jpeg_components(b: &[u8]) -> Option<u8> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marker = b[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        // SOF0..SOF15 hold the frame header, except C4/C8/CC which are other things.
        if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
            return Some(b[i + 9]);
        }
        i += 2 + len;
    }
    None
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn done(out: &Path, detail: String) -> JobResult {
    JobResult {
        message: format!("Saved {}", file_name(out)),
        detail,
        output: out.to_string_lossy().into_owned(),
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into())
}

fn first_dir(paths: &[PathBuf]) -> PathBuf {
    paths
        .first()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// "<dir>/<stem><suffix>.<ext>", or "... (2).<ext>" etc. if that exists.
/// An empty ext makes a folder name.
pub fn unique_path(dir: PathBuf, stem: &str, suffix: &str, ext: &str) -> PathBuf {
    let dot = if ext.is_empty() { String::new() } else { format!(".{ext}") };
    let mut path = dir.join(format!("{stem}{suffix}{dot}"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem}{suffix} ({n}){dot}"));
        n += 1;
    }
    path
}

pub fn human_size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KB", (b / 1024.0).max(1.0))
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests {
    //! Runs every tool on made-up files. Set NOTCHY_TEST_OUT=/some/dir to keep
    //! the results and open them; otherwise a temp folder is used.
    use super::*;

    fn out_dir() -> PathBuf {
        let dir = std::env::var("NOTCHY_TEST_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("notchy-pdf-test"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A colorful 2400x1600 picture (big enough to be worth compressing).
    fn picture() -> image::RgbImage {
        image::RgbImage::from_fn(2400, 1600, |x, y| {
            image::Rgb([(x / 10) as u8, (y / 7) as u8, ((x + y) / 15) as u8])
        })
    }

    #[test]
    fn all_tools() {
        let dir = out_dir();
        let png = dir.join("photo.png");
        let jpg = dir.join("scan.jpg");
        picture().save(&png).unwrap();
        let tall = image::imageops::rotate90(&picture());
        DynamicImage::ImageRgb8(tall).save(&jpg).unwrap();

        // Images -> PDF (one landscape PNG page, one portrait JPEG page)
        let r = run_tool("images", &[png.clone(), jpg.clone()]).unwrap();
        println!("images: {} | {}", r.message, r.detail);
        let made = PathBuf::from(&r.output);
        assert_eq!(Document::load(&made).unwrap().get_pages().len(), 2);

        // Compress: the PNG page is stored losslessly, so it should shrink.
        let r = run_tool("compress", &[made.clone()]).unwrap();
        println!("compress: {} | {}", r.message, r.detail);
        assert!(!r.output.is_empty(), "expected a smaller file");
        assert_eq!(Document::load(&r.output).unwrap().get_pages().len(), 2);

        // Merge the same file twice -> 4 pages
        let r = run_tool("merge", &[made.clone(), made.clone()]).unwrap();
        println!("merge: {} | {}", r.message, r.detail);
        let merged = PathBuf::from(&r.output);
        assert_eq!(Document::load(&merged).unwrap().get_pages().len(), 4);

        // Split -> 4 files of 1 page
        let r = run_tool("split", &[merged.clone()]).unwrap();
        println!("split: {} | {}", r.message, r.detail);
        let files: Vec<_> = std::fs::read_dir(&r.output).unwrap().collect();
        assert_eq!(files.len(), 4);
        for f in files {
            assert_eq!(Document::load(f.unwrap().path()).unwrap().get_pages().len(), 1);
        }

        // Rotate
        let r = run_tool("rotate", &[made.clone()]).unwrap();
        println!("rotate: {} | {}", r.message, r.detail);
        let doc = Document::load(&r.output).unwrap();
        for id in doc.get_pages().values() {
            assert_eq!(doc.get_dictionary(*id).unwrap().get(b"Rotate").unwrap().as_i64().unwrap(), 90);
        }

        // Never overwrites: running again makes "... (2).pdf"
        let again = run_tool("rotate", &[made.clone()]).unwrap();
        assert!(again.output.ends_with("-rotated (2).pdf"));

        // Wrong input gives a friendly error, not a crash
        assert!(run_tool("merge", &[made.clone()]).is_err());
        assert!(run_tool("compress", &[png.clone()]).is_err());

        // PDF -> pictures: the two pictures come back out (the JPEG as-is).
        let r = run_tool("pdf-images", &[made.clone()]).unwrap();
        println!("pdf-images: {} | {}", r.message, r.detail);
        let mut files: Vec<_> = std::fs::read_dir(&r.output).unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        assert_eq!(files.len(), 2);
        assert!(files[0].to_string_lossy().ends_with("-01.png"));
        assert!(files[1].to_string_lossy().ends_with("-02.jpg"));
        assert_eq!(image::image_dimensions(&files[0]).unwrap(), (2400, 1600));
    }

    #[test]
    fn picture_tools() {
        let dir = out_dir().join("pictures");
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("logo.png");
        let jpg = dir.join("photo.jpg");
        // PNG with a see-through half, to check JPEG paints it white.
        image::RgbaImage::from_fn(400, 300, |x, y| {
            image::Rgba([(x / 2) as u8, (y / 2) as u8, 90, if x < 200 { 255 } else { 0 }])
        })
        .save(&png)
        .unwrap();
        DynamicImage::ImageRgb8(picture()).save(&jpg).unwrap();
        let fmt = |p: &str| image::ImageReader::open(p).unwrap().with_guessed_format().unwrap().format().unwrap();

        // Change file type
        let r = run_tool("to-jpg", &[png.clone()]).unwrap();
        println!("to-jpg: {} | {}", r.message, r.detail);
        assert!(r.output.ends_with("logo.jpg"));
        assert_eq!(fmt(&r.output), image::ImageFormat::Jpeg);
        let px = image::open(&r.output).unwrap().to_rgb8().get_pixel(390, 10).0;
        assert!(px.iter().all(|&c| c > 240), "see-through part should be white, got {px:?}");

        let r = run_tool("to-webp", &[png.clone(), jpg.clone()]).unwrap();
        println!("to-webp: {} | {}", r.message, r.detail);
        assert_eq!(r.message, "Saved 2 pictures");
        assert_eq!(fmt(&r.output), image::ImageFormat::WebP);
        assert_eq!(image::image_dimensions(&r.output).unwrap(), (400, 300));

        let r = run_tool("to-png", &[jpg.clone()]).unwrap();
        assert!(r.output.ends_with("photo.png"));
        // Already PNG: a friendly error, nothing written.
        let e = run_tool("to-png", &[png.clone()]).err().unwrap();
        assert_eq!(e, "logo.png is already PNG");

        // Resize
        let r = run_tool("resize-50", &[jpg.clone()]).unwrap();
        println!("resize-50: {} | {}", r.message, r.detail);
        assert!(r.output.ends_with("photo-half.jpg"));
        assert_eq!(image::image_dimensions(&r.output).unwrap(), (1200, 800));
        let r = run_tool("resize-25", &[png.clone()]).unwrap();
        assert!(r.output.ends_with("logo-quarter.png"));
        assert_eq!(image::image_dimensions(&r.output).unwrap(), (100, 75));
        let r = run_tool("resize-1280", &[jpg.clone(), png.clone()]).unwrap();
        println!("resize-1280: {} | {}", r.message, r.detail);
        assert!(r.detail.contains("skipped 1"), "small logo is skipped");
        assert_eq!(image::image_dimensions(&r.output).unwrap(), (1280, 853));

        // Shrink: a quality-70 JPEG of a big PNG is much smaller.
        let big = dir.join("big.png");
        DynamicImage::ImageRgb8(picture()).save(&big).unwrap();
        let r = run_tool("shrink-img", &[big.clone()]).unwrap();
        println!("shrink-img: {} | {}", r.message, r.detail);
        assert!(r.output.ends_with("big-small.jpg"));
        assert!(std::fs::metadata(&r.output).unwrap().len() < std::fs::metadata(&big).unwrap().len());

        // Never overwrites
        let again = run_tool("resize-50", &[jpg.clone()]).unwrap();
        assert!(again.output.ends_with("photo-half (2).jpg"));

        // Not a picture: an error, not a crash
        let fake = dir.join("fake.png");
        std::fs::write(&fake, b"hello").unwrap();
        assert!(run_tool("to-jpg", &[fake]).is_err());
        assert!(run_tool("pdf-images", &[png.clone()]).is_err());
    }
}
