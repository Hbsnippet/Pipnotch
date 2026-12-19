# Prompt 1: fix the Spotify / media thumbnail bug

Paste into Claude Code (start in plan mode: Shift+Tab twice).

---

Bug in the media card (Spotify through Windows media controls): on some tracks the album art does not show (placeholder vinyl stays) or the art/layout jumps out of place, randomly, same song works on replay.

First, do NOT change code. Find and show me:
1. Where we read now-playing info (likely `GlobalSystemMediaTransportControlsSessionManager` / `TryGetMediaPropertiesAsync` in Rust via the `windows` crate) and how the thumbnail stream is read and sent to the frontend.
2. The media card component and its CSS for the art box and the title/artist text.

Then check these likely causes and tell me which ones apply, with the line numbers:
- **Thumbnail arrives late.** Windows often fires `MediaPropertiesChanged` with the new title first and `Thumbnail == None` or an empty stream, then fires again 100–1500 ms later. If we read once, we miss it.
- **Stale async result.** Track A's thumbnail read finishes after track B started, so A's art (or "no art") overwrites B. Needs a track key (title + artist + album) or a generation counter; drop results that don't match the current key.
- **Partial stream read.** Reading `Size()` bytes in one `ReadAsync` can return fewer bytes; must loop until the full size is read. 0-byte result = treat as "not ready", not "no art".
- **Wrong MIME.** Building a `data:image/jpeg` URL for a PNG thumbnail (or vice versa). Use the stream `ContentType()`, or sniff magic bytes.
- **Layout breakout.** Long titles inside a flex row without `min-width: 0` push the art box; non-square art (podcasts, local files) with no fixed box resizes the card.

Fix plan I expect (explain before coding, keep changes small, I want to understand each one):
- Backend: on properties change, compute `track_key`. Try reading the thumbnail; if missing/empty, retry at 150 ms, 400 ms, 900 ms, 1800 ms while `track_key` is unchanged. Emit `{ track_key, title, artist, art: Option<data_url> }`. Cache art by `track_key` (small LRU, ~30 entries) so replays are instant.
- Frontend: ignore any payload whose `track_key` != current. Preload the new image (`new Image()`, wait `onload`) before swapping, so no flash/empty frame. Keep the old art visible until the new one is decoded, fall back to placeholder only after the final retry fails.
- CSS: art box fixed `width/height` + `aspect-ratio: 1`, `flex: none`, `object-fit: cover`, `border-radius`. Text column `min-width: 0; flex: 1`, title/artist `white-space: nowrap; overflow: hidden; text-overflow: ellipsis`.

Add a debug log line per track: key, attempt number, bytes, mime, so I can verify on the songs that failed. Then give me a 5-step manual test (skip tracks fast, play a podcast, play a local file, pause/resume, switch from Spotify to YouTube in the browser).
