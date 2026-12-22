"""Run with python tests/motion.py. Sample real Chromium frames at fractional DPI."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


root = Path(__file__).resolve().parents[1] / "src"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=root))
Thread(target=server.serve_forever, daemon=True).start()

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")
    page = browser.new_page(viewport={"width": 560, "height": 260}, device_scale_factor=1.25)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("""
      window.events = {};
      window.__TAURI__ = {
        event: {listen(name, fn) { events[name] = payload => fn({payload}); }},
        core: {async invoke(cmd, args) {
          if (cmd === 'set_hit_rect') window.hit = args.rect;
          return null;
        }}
      };
    """)
    page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
    page.evaluate("""
      events.settings({...state.settings, theme: 'sorbet', hover_delay_ms: 0,
                       hidden_tabs: ['capture', 'phone', 'tools']});
      events.media({track_id: 'a', title: 'Test', artist: 'Artist', playing: false});
    """)
    page.evaluate("document.fonts.ready")
    anchors = page.evaluate("""() => {
      const anchors = document.querySelectorAll(
        '.tabs button:not([hidden]) svg, .hd-gear, .view.compact, .compact-time, ' +
        '.companion-wrap, .charge-chip, .bars, .player');
      function frame() {
        const box = notch.getBoundingClientRect();
        const positions = [...anchors].map(el => {
          const {x, y, width, height} = el.getBoundingClientRect();
          return [x, y, width, height];
        });
        // The pill's width is the clip mask's --w (the box itself is window-wide).
        return {width: parseFloat(getComputedStyle(notch).getPropertyValue('--w')), height: box.height, positions};
      }
      window.sample = async (action, duration) => {
        // Dispatch on a frame boundary so the old animation cannot advance between
        // our starting measurement and an interrupted transition.
        await new Promise(requestAnimationFrame);
        const frames = [frame()];
        if (typeof action === 'boolean') events.hover(action);
        else document.querySelector('[data-tab="' + action + '"]').click();
        const start = performance.now();
        do {
          await new Promise(requestAnimationFrame);
          frames.push(frame());
        } while (performance.now() - start < duration);
        return frames;
      };
      window.positions = () => frame().positions;
      return positions();
    }""")

    def sample(action, duration=450):
        frames = page.evaluate("args => sample(...args)", [action, duration])
        for frame in frames:
            assert frame["positions"] == anchors, (action, frame, anchors)
        return frames

    def transition(action, width, height):
        frames = sample(action, 750 if action is False else 550)
        for axis, target in [("width", width), ("height", height)]:
            values = [frame[axis] for frame in frames]
            assert values[-1] == target, (action, axis, values)
            assert values == sorted(values, reverse=values[0] > target), (action, axis, values)
            if values[0] != target:
                assert len(set(values)) > 2, (action, axis, "instant jump")
        assert page.evaluate("hit") == dict(x=(560-width)/2, y=8 if height == 24 else 0,
                                            w=width, h=height if height == 24 else height+8)

    transition(True, 460, 244)
    transition("media", 460, 140)
    transition("clip", 530, 244)
    transition("timer", 460, 200)
    transition("quick", 460, 208)
    # The optional tabs use the same click handler when launched from Shortcuts.
    transition("tools", 460, 234)
    transition("phone", 460, 196)
    transition("capture", 460, 164)
    transition("usage", 460, 200)
    # Agents tab: 158 tall with no sessions, 134 with one working block (no reply box, so no
    # bottom row; 170 with it). agentsHeight in main.js.
    transition("agents", 530, 158)
    page.evaluate("""() => { const t = Date.now(); agents.list = [{ key: "Claude:1", agent: "Claude",
      folder: "notchy", prompt: "x", step: "Edit a.rs", steps: ["Read b.rs"], state: "working",
      since: t, until: 0, updated: t, added: 1, removed: 0 }]; render(); }""")
    page.wait_for_timeout(600)
    assert page.evaluate("hit").get("h") == 134 + 8, page.evaluate("hit")
    page.evaluate("agents.list = []; render()")
    page.wait_for_timeout(600)
    sample("clip", 75)
    sample("media", 65)
    sample("clip", 80)
    transition("media", 460, 140)
    transition(False, 110, 24)
    transition(True, 460, 140)
    transition(False, 110, 24)
    # Re-enter while closing. The native hover debounce still applies.
    transition(True, 460, 140)
    sample(False, 310)
    frames = sample(True, 600)
    assert all(110 <= f["width"] <= 460 and 24 <= f["height"] <= 140 for f in frames)
    assert frames[-1]["width"] == 460
    transition(False, 110, 24)

    # Each compact variant must keep its own contents while fading.
    for setup, width in [
        ("events.power({charging:true, plugged:true, percent:55})", 110),  # no bolt in the resting pill any more
        ("events.power(null); events.power({charging:true, plugged:true, percent:55})", 178),
        ("events.power(null); events.media({...state.media, playing:true})", 200),
    ]:
        page.evaluate(setup)
        page.wait_for_function("w => parseFloat(getComputedStyle(notch).getPropertyValue('--w')) === w", arg=width)
        anchors = page.evaluate("positions()")
        transition(True, 460, 140)
        transition(False, width, 24)
    # Clicking a button that opens a SMALLER page must not leave the mouse outside the notch:
    # the old hover zone stays until the mouse reaches the new page.
    # (Hiding 4+ tabs = the tallest Shortcuts page (240): its last button is below other pages.)
    page.evaluate("hide => { events.settings({...state.settings, hidden_tabs: hide}); events.hover(true); state.tab = 'quick'; render(); }", ["capture", "phone", "tools"])
    page.wait_for_function("mode() === 'quick'")
    page.wait_for_timeout(500)
    kept = 0
    in_hit = "([x, y]) => x >= hit.x && x <= hit.x + hit.w && y >= hit.y && y <= hit.y + hit.h"
    for name, tall, hide in [("tools", 234, ["capture", "phone", "tools"]), ("phone", 196, ["capture", "phone", "tools"]),
                             ("usage", 200, ["media", "timer", "phone", "usage"])]:
        page.evaluate("hide => events.settings({...state.settings, hidden_tabs: hide})", hide)
        page.evaluate("state.tab = 'quick'; render()")
        page.wait_for_timeout(450)
        box = page.evaluate("""t => { const r = document.querySelector('.quick [data-launch="' + t + '"]').getBoundingClientRect();
            return [r.x + r.width / 2, r.bottom - 3]; }""", name)
        page.mouse.move(*box)
        page.mouse.down()
        page.mouse.up()
        page.wait_for_function("m => mode() === m", arg=name)
        page.wait_for_timeout(450)
        kept += page.evaluate("waitingRect !== null")
        assert page.evaluate(in_hit, box), (name, box, page.evaluate("hit"))
        page.mouse.move(box[0], 100, steps=3)  # onto the new page: the zone fits it again
        assert page.evaluate("hit.h") == tall + 8, (name, page.evaluate("hit"))
    assert kept, "no page needed the kept zone: this test checks nothing"
    assert not errors, errors
    browser.close()
server.shutdown()
print("Stable icons, clock, player, shell motion and hit rectangles passed")
