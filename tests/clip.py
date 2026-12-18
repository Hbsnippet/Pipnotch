"""Chromium with mocked Windows commands. Run with python tests/clip.py."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from shutil import which
from threading import Thread

from playwright.sync_api import sync_playwright, expect


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


root = Path(__file__).resolve().parents[1] / "src"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=root))
Thread(target=server.serve_forever, daemon=True).start()

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=which("chromium"))
    page = browser.new_page(viewport={"width": 560, "height": 260})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.set_default_timeout(2500)
    page.add_init_script("""
      window.calls = [];
      window.events = {};
      window.__TAURI__ = {
        event: {listen(name, cb) {events[name] = payload => cb({payload});}},
        core: {async invoke(cmd, args) {
          calls.push([cmd, args]);
          if(cmd === 'clip_park') events.clipboard([{id:8,text:"Report.pdf",path:args.paths[0]}]);
          return null;
        }}
      };
    """)
    page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
    page.evaluate("events.hover(true)")
    find = page.locator
    page.wait_for_timeout(750)
    assert not errors, errors
    find('[data-tab=quick]').hover()
    page.wait_for_timeout(550)
    find('[data-launch=camera]').click()
    assert page.evaluate("calls.some(([c,a])=> c==='connection_settings' && a.kind==='camera')")
    find('[data-launch=capture]').click()
    find('[data-shot=record]').click()
    assert page.evaluate("calls.some(([c,a])=>c==='screenshot_snip' && a.record)")
    find('[data-tab=clip]').click()
    page.evaluate("""events.clipboard([{id:1,text:"My notes for tomorrow"},{id:2,text:"https://example.org",pinned:true},
        {id:3,text:"#ffca12"},{id:4,text:"let x = 1;"},{id:5,text:"Secrets",category:"Private"}])""")
    page.wait_for_timeout(550)
    expect(find("article")).to_have_count(4)
    find(".clip-bar input").fill("notes")
    expect(find("article")).to_have_count(1)
    find("article").click(button="right")
    find(".clip-menu button",has_text="Pin").click()
    assert page.evaluate("calls.some(([c,a])=>c==='clip_edit' && a.action==='pin')")
    page.evaluate("""events['tauri://drag-enter'](); events['tauri://drag-drop']({paths:['C:/Report.pdf']})""")
    expect(find(".file")).to_have_count(1)
    page.wait_for_timeout(500)
    box = find(".file").bounding_box()
    page.mouse.move(box["x"]+30,box["y"]+30)
    page.mouse.down()
    page.mouse.move(12,252,steps=10)
    page.mouse.up()
    assert page.evaluate("calls.some(([c,a])=>c==='clip_drag' && a.id===8)")
    assert not errors,errors
    browser.close()
