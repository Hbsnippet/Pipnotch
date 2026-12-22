"""Agents tab: finished card (✕ dismiss, shrink to a chip after 2 min, reply-after-finish
box), Claude's own questions (AskUserQuestion) and the answer's simple markdown (agentMarkdown in main.js).

Part 1: mocked Tauri (records invoke calls). Part 2: demos agents-wake / agents-chip in all
3 themes, no JS errors. Run: python tests/agents.py  (screenshots → $NOTCHY_SHOTS, default /tmp)
"""
import os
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
shots = Path(os.environ.get("NOTCHY_SHOTS", "/tmp"))
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=root))
Thread(target=server.serve_forever, daemon=True).start()
url = f"http://127.0.0.1:{server.server_port}/index.html"

MOCK = """
  window.calls = [];
  window.events = {};
  window.__TAURI__ = {
    event: { listen(name, cb) { events[name] = payload => cb({payload}); } },
    core: { async invoke(cmd, args) { calls.push([cmd, args]);
      if (cmd === "agent_send") return "woken";
      if (cmd === "agent_reveal") return null;
      return null; } }
  };
"""

MD = [
    ("## Done", "Done"),
    ("Plain <b>x</b> & y", "Plain &lt;b&gt;x&lt;/b&gt; &amp; y"),
    ("Use `a<b>` now", "Use <code>a&lt;b&gt;</code> now"),
    ("**bold** and __too__", "<b>bold</b> and <b>too</b>"),
    ("- item one\n* item two\n+ three", "item one\nitem two\nthree"),
    ("1. first", "1. first"),
    ("> quoted", "quoted"),
    ("See [the site](https://example.com)", "See the site"),
    ("[evil](javascript:alert(1))", "evil"),
    ("Edit [main.js](src/main.js:12)",
     'Edit <button type="button" class="ag-link" data-path="src/main.js:12" title="Show in folder">main.js</button>'),
    ('[x"y](a"b.md)', 'x&quot;y'),  # odd link target: no closing match → text stays escaped
    ("```js\nlet a = 1 < 2;\n```", "<code>let a = 1 &lt; 2;</code>"),
    ("a\n\n---\nb", "a\nb"),
    ("- [x] done task", "done task"),
    ("**[file](C:\\x\\y.txt)**", "<b>[file](C:\\x\\y.txt)</b>"),
]

errors = []
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=which("chromium") or "/opt/pw-browsers/chromium")
    page = b.new_page(viewport={"width": 700, "height": 420})
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.add_init_script(MOCK)
    page.goto(url)
    page.wait_for_timeout(300)

    # ---- markdown ----
    for src, want in MD:
        got = page.evaluate("t => agentMarkdown(t)", src)
        if src.startswith('[x"y]'):
            assert "<button" not in got or "&quot;" in got, got
            continue
        assert got == want, f"{src!r}: got {got!r}, want {want!r}"

    # ---- finished card: ✕, chip after 2 min, reply after finish ----
    page.evaluate("""() => { state.tab = "agents"; state.hovering = true; state.pinned = true; render(); }""")
    page.evaluate("""() => { const t = Date.now();
      events.agents([{ key: "Claude:1", agent: "Claude", folder: "notchy", prompt: "fix it", step: "Finished",
        steps: [], state: "done", since: t - 60000, until: t - 30000, updated: t - 30000, added: 0, removed: 0,
        queued: [], hold_until: 0, wake_until: t + 500000, ask: null, tokens: 0, context_max: 0,
        plan_done: 0, plan_total: 0, answer: "Changed [a.rs](src/a.rs) and **b**" }]); }""")
    page.wait_for_timeout(400)
    assert page.locator(".ag-card .ag-close").count() == 1
    assert page.locator(".ag-answer b").inner_text() == "b"
    assert "starts again" in page.locator(".ag-input").get_attribute("placeholder")
    assert not page.locator(".ag-input").is_disabled()
    page.locator(".ag-link").click()
    assert page.evaluate("calls.some(c => c[0] === 'agent_reveal' && c[1].path === 'src/a.rs')")
    page.locator(".ag-input").click()
    page.locator(".ag-input").fill("now the docs")
    page.keyboard.press("Enter")
    page.wait_for_timeout(200)
    assert page.evaluate("calls.some(c => c[0] === 'agent_send' && c[1].text === 'now the docs')")
    assert "starting" in page.locator(".ag-hint").inner_text()

    # finished 3 min ago → only a chip + "No agents running"; height 186
    page.evaluate("""() => { const a = agents.list[0]; const t = Date.now();
      events.agents([{ ...a, until: t - 180000, updated: t - 180000, wake_until: 0 }]); }""")
    page.wait_for_timeout(500)
    assert page.locator(".view.agents.empty").count() == 1
    assert page.locator(".ag-chip.old").count() == 1
    assert page.evaluate("agentsHeight()") == 186
    # click the chip → its block opens again (134: no reply reaches it, so no bottom row),
    # click ✕ → gone, empty state (158)
    page.evaluate("() => { agents.hint = null; }")  # the "Sent" note from above is over
    page.locator(".ag-chip span:nth-child(2)").click()
    page.wait_for_timeout(200)
    assert page.evaluate("agentsHeight()") == 134, page.evaluate("agentsHeight()")
    assert page.locator(".ag-reply").is_hidden()
    page.locator(".ag-chip .ag-x").click() if page.locator(".ag-chip").count() else page.locator(".ag-close").click()
    page.wait_for_timeout(200)
    assert page.evaluate("calls.some(c => c[0] === 'agent_dismiss' && c[1].key === 'Claude:1')")
    assert page.evaluate("agentsHeight()") == 158
    assert "No agents running" in page.locator(".ag-empty-box").inner_text()

    # the 2-min shrink happens on time (one timer, no ticking clock)
    page.evaluate("""() => { const t = Date.now(); agents.hint = null;
      events.agents([{ ...{ key: "Claude:2", agent: "Claude", folder: "x", prompt: "p", step: "Finished", steps: [],
        state: "done", since: t - 200000, added: 0, removed: 0, queued: [], hold_until: 0, wake_until: 0, ask: null,
        tokens: 0, context_max: 0, plan_done: 0, plan_total: 0, answer: "ok" },
        until: t - 120000 + 600, updated: t - 120000 + 600 }]); }""")
    page.wait_for_timeout(200)
    assert page.evaluate("agentsHeight()") == 134
    assert page.evaluate("agents.tick") == 0  # nothing ticking for a finished session
    page.wait_for_timeout(900)
    assert page.evaluate("agentsHeight()") == 186, page.evaluate("agentsHeight()")

    # ---- Claude's own question (AskUserQuestion, question.rs) ----
    page.evaluate("""() => { const t = Date.now(); calls.length = 0; agents.hint = null;
      window.quizRow = (live) => ({ key: "Claude:q", agent: "Claude", folder: "", prompt: "ask me", step: "Question: color",
        steps: [], state: "waiting", since: t - 5000, until: 0, updated: t, added: 0, removed: 0, queued: [],
        hold_until: 0, wake_until: 0, ask: null, tokens: 0, context_max: 0, plan_done: 0, plan_total: 0, answer: "",
        quiz: { id: live ? 9 : 10, live, until: live ? t + 200000 : 0, items: [
          { question: "Favorite color?", header: "Color", multi: false,
            options: [{ label: "Blue", description: "cool" }, { label: "Red", description: "" }] },
          { question: "Fruits?", header: "Fruit", multi: true,
            options: [{ label: "Apple", description: "" }, { label: "Mango", description: "" }, { label: "Kiwi", description: "" }] },
          { question: "Name?", header: "", multi: false, options: [{ label: "A", description: "" }] } ] } });
      events.agents([quizRow(true)]); }""")
    page.wait_for_timeout(300)
    assert page.locator(".ag-card[data-quiz]").count() == 1
    assert page.evaluate("agentsHeight()") == 204  # 170 + options row 34
    assert "1 of 3" in page.locator(".ag-qtag").inner_text()
    assert page.locator(".ag-opts .ag-opt").all_inner_texts() == ["Blue", "Red"]
    assert "Something else" in page.locator(".ag-input").get_attribute("placeholder")
    page.locator(".ag-opts .ag-opt", has_text="Blue").click()           # page 1 → Blue
    page.wait_for_timeout(100)
    assert "2 of 3" in page.locator(".ag-qtag").inner_text()
    assert page.locator(".ag-qnext").is_disabled()                       # multi: pick first
    page.locator(".ag-opts .ag-opt", has_text="Kiwi").click()
    page.locator(".ag-opts .ag-opt", has_text="Apple").click()
    page.locator(".ag-qnext").click()                                    # → "Apple, Kiwi" (Claude's order)
    page.wait_for_timeout(100)
    assert "3 of 3" in page.locator(".ag-qtag").inner_text()
    page.locator(".ag-qback").click()                                    # back keeps the picks
    page.wait_for_timeout(100)
    assert page.locator(".ag-opts .ag-opt.on").all_inner_texts() == ["Apple", "Kiwi"]
    page.locator(".ag-qnext").click()
    page.wait_for_timeout(100)
    # page 3: typed text answers it (not queued), then the box lets go of the keyboard
    page.locator(".ag-input").click()
    page.locator(".ag-input").fill("blue")
    page.keyboard.press("Enter")
    page.wait_for_timeout(200)
    sent = page.evaluate("calls.filter(c => c[0] === 'agent_quiz')")
    assert sent == [["agent_quiz", {"id": 9, "answers": {"Favorite color?": "Blue", "Fruits?": "Apple, Kiwi", "Name?": "blue"}}]], sent
    assert not page.evaluate("calls.some(c => c[0] === 'agent_send')")
    assert page.evaluate("state.typing") is False
    assert "Answered" in page.locator(".ag-hint").inner_text()
    # the notch is NOT pinned open by a waiting question: mouse away → closes to the pill
    # with the needs-you mark
    page.evaluate("() => { state.hovering = false; render(); }")
    page.wait_for_timeout(200)
    assert page.evaluate("mode()") != "agents" and page.evaluate("lastPinned") is False
    assert page.locator(".agent-pill.show .ag-ask").count() == 1
    # needs-you past its give-up time (answered somewhere we never heard of): no stuck "!"
    page.evaluate("() => { const r = quizRow(false); r.wait_until = Date.now() + 400; events.agents([r]); state.tab = 'home'; }")
    page.wait_for_timeout(200)
    assert page.locator(".agent-pill.show .ag-ask").count() == 1
    page.wait_for_timeout(500)
    assert page.locator(".agent-pill.show .ag-ask").count() == 0
    assert page.locator(".agent-pill.show .ag-dot").count() == 1
    # hovering the mark opens that session on the Agents tab
    page.evaluate("() => document.querySelector('.agent-pill').dispatchEvent(new PointerEvent('pointerenter'))")
    assert page.evaluate("state.tab") == "agents" and page.evaluate("agents.sel") == "Claude:q"
    # read-only (notch stopped waiting): buttons off, box says answer in Claude's window
    page.evaluate("() => { state.hovering = true; events.agents([quizRow(false)]); render(); }")
    page.wait_for_timeout(200)
    page.evaluate("() => { agents.hint = null; render(); }")
    assert page.locator(".ag-opts .ag-opt:disabled").count() == 2
    assert page.locator(".ag-reply").is_hidden()  # typing there would reach nobody
    page.locator(".ag-opts .ag-opt", has_text="Red").click(force=True)
    assert page.evaluate("calls.filter(c => c[0] === 'agent_quiz').length") == 1
    # answered in Claude's window → PostToolUse clears the quiz → card back to normal
    page.evaluate("() => { const r = quizRow(true); r.quiz = null; r.state = 'working'; events.agents([r]); }")
    page.wait_for_timeout(200)
    assert page.locator(".ag-card[data-quiz]").count() == 0 and page.evaluate("agentsHeight()") == 134
    # working, nothing asked: no box that would only queue ("2 to send" looked broken)
    assert page.locator(".ag-reply").is_hidden()

    # ---- Codex stopped in its own window (Interrupt hook / 60 s quiet check, agents.rs) ----
    # Shown as ended: "Stopped", ✕ to drop it, no ticking "Thinking… 1:01" timer, no step count.
    page.evaluate("""() => { const t = Date.now(); agents.hint = null; agents.peek = null;
      events.agents([{ key: "Codex:s", agent: "Codex", folder: "app", prompt: "build it", step: "Stopped",
        steps: [], state: "done", since: t - 61000, until: t - 1000, updated: t - 1000, added: 0, removed: 0,
        queued: [], hold_until: 0, wake_until: 0, ask: null, tokens: 0, context_max: 0,
        plan_done: 0, plan_total: 0, answer: "" }]); }""")
    page.wait_for_timeout(300)
    card = page.locator(".ag-card").first.inner_text()
    assert "Stopped" in card and "Thinking" not in card, card
    assert page.locator(".ag-card .ag-close").count() == 1
    assert page.evaluate("agents.tick") == 0
    assert page.evaluate("agentStepCount(agents.list[0])") == 0

    # ---- Codex (owner, v0.1.5): never a reply box or question chips, whatever its state.
    # It asks in its own chat; the done card shows its summary (read-only). Allow/Deny stays.
    for extra in ["{}", "{ state: 'working', step: 'Run: cargo test', until: 0 }",
                  "{ hold_until: Date.now() + 30000 }", "{ wake_until: Date.now() + 500000 }",
                  "{ state: 'waiting', ask: { id: 9, question: 'Ship it?', options: ['Yes', 'No'], until: Date.now() + 60000 } }"]:
        page.evaluate("""(extra) => { const t = Date.now(); agents.hint = null; agents.peek = null; agents.sel = null;
          events.agents([{ key: "Codex:r", agent: "Codex", folder: "app", prompt: "ask me something",
            step: "Finished", steps: [], state: "done", since: t - 9000, until: t - 1000, updated: t - 1000,
            added: 0, removed: 0, queued: [], hold_until: 0, wake_until: 0, ask: null, tokens: 0, context_max: 0,
            plan_done: 0, plan_total: 0, answer: "Which database should I use: Postgres or SQLite?",
            ...(new Function("return " + extra))() }]); }""", extra)
        page.wait_for_timeout(200)
        assert page.locator(".ag-reply").is_hidden(), extra
        assert page.locator(".ag-card .ag-opt, .ag-card .ag-q, .ag-opts button").count() == 0, extra
        assert page.evaluate("replyMode(agents.list[0])") == "off", extra
        if extra == "{}":  # done: its question shows as the read-only Done answer
            assert "Postgres or SQLite?" in page.locator(".ag-card").first.inner_text()
    # Allow/Deny from Codex's hooks still shows
    page.evaluate("""() => { const r = { ...agents.list[0], state: 'waiting', ask: null };
      state.approvals = [{ id: 11, key: "Codex:r", agent: "Codex", project: "app", tool: "Bash",
        summary: "Run: cargo test", can_always: false, can_edits: false }];
      events.agents([r]); }""")
    page.wait_for_timeout(200)
    assert page.locator(".ag-card .ag-dec.allow").count() == 1 and page.locator(".ag-reply").is_hidden()
    page.evaluate("() => { state.approvals = []; render(); }")

    # ---- two Claude + two Codex sessions at once (same event stream as the Rust test
    # agents_claude_and_codex_interleaved): own chips, own cards, no mixing, no stuck "!" ----
    page.evaluate("""() => { const t = Date.now(); agents.hint = null; agents.peek = null; agents.sel = null;
      window.row = (key, agent, folder, prompt, step, st, extra = {}) => ({ key, agent, folder, prompt, step,
        steps: [], state: st, since: t - 30000, until: st === "done" ? t - 1000 : 0, updated: t - 1000,
        wait_until: st === "waiting" ? t + 300000 : 0, added: 0, removed: 0, queued: [], hold_until: 0,
        wake_until: 0, ask: null, tokens: 0, context_max: 0, plan_done: 0, plan_total: 0, answer: "", ...extra });
      window.four = (c1, x2) => events.agents([
        row("Claude:c1", "Claude", "api", "claude one", ...c1),
        row("Codex:x2", "Codex", "cli", "codex two", ...x2),
        row("Claude:c2", "Claude", "docs", "claude two", "Thinking…", "working"),
        row("Codex:x1", "Codex", "web", "codex one", "Run: npm run build", "working")]);
      four(["Run: rm -rf target", "waiting"], ["Run: git push", "waiting"]); }""")
    page.wait_for_timeout(300)
    chips = page.evaluate("[...document.querySelectorAll('.ag-chip')].map(c => [c.dataset.key, c.dataset.state])")
    assert sorted(chips) == sorted([["Claude:c1", "waiting"], ["Codex:x2", "waiting"], ["Claude:c2", "working"],
                                    ["Codex:x1", "working"]]), chips
    # a waiting one is shown first; clicking each chip shows only that session
    assert page.evaluate("agentSelected().state") == "waiting"
    for key, want, other in [("Codex:x1", "codex one", "claude"), ("Claude:c2", "claude two", "codex"),
                             ("Codex:x2", "codex two", "claude"), ("Claude:c1", "claude one", "codex")]:
        page.locator(f".ag-chip[data-key='{key}'] span:nth-child(2)").click()
        page.wait_for_timeout(150)
        card = page.locator(".ag-card").first.inner_text()
        assert want in card and other not in card.lower(), (key, card)
    # Claude allowed in the notch, Codex stopped in its own window: no "!" anywhere
    page.evaluate("""() => { four(["Run: rm -rf target", "working"], ["Stopped", "done"]); state.hovering = false;
      state.pinned = false; state.tab = "home"; render(); }""")
    page.wait_for_timeout(300)
    assert page.locator(".agent-pill.show .ag-ask").count() == 0
    assert page.locator(".agent-pill.show .ag-dot").count() == 1
    page.evaluate("() => { state.hovering = true; state.tab = 'agents'; render(); }")
    page.wait_for_timeout(200)
    assert page.evaluate("document.querySelector(\".ag-chip[data-key='Codex:x2']\").dataset.state") == "done"
    page.close()

    # ---- alert pill: own mark + colour per agent, long detail dropped, two alerts never mixed ----
    page = b.new_page(viewport={"width": 700, "height": 300})
    page.on("pageerror", lambda e: errors.append(f"pill: {e}"))
    page.add_init_script(MOCK)
    page.goto(url)
    page.wait_for_timeout(400)
    PILL = """() => { const e = document.querySelector('.alert-text'), m = e.querySelector('.al-mark');
      const n = document.querySelector('#notch').getBoundingClientRect(), r = e.getBoundingClientRect();
      const tok = (v) => { const d = document.createElement('i'); d.style.color = `var(${v})`; document.body.append(d);
        const c = getComputedStyle(d).color; d.remove(); return c; };
      return { mode: document.querySelector('#notch').className, agent: e.dataset.agent, key: e.dataset.key,
        text: e.innerText.replace(/\\s+/g, ' '), mark: m && getComputedStyle(m).color,
        title: getComputedStyle(e.querySelector('.al-title b')).color, claude: tok('--agent-claude'), codex: tok('--agent-codex'),
        detail: !!e.querySelector('.al-detail'), fits: e.scrollWidth <= ALERT_TEXT_W && r.right <= n.right && r.left >= n.left,
        oneLine: r.height <= n.height && r.top >= n.top && r.bottom <= n.bottom, queue: alertQueue.map(q => q.key) }; }"""
    page.evaluate("""() => { state.settings.claude_alerts = true; state.hovering = false; state.tab = 'home';
      events['claude-alert']({ kind: 'done', agent: 'Claude', key: 'Claude:a', project: 'web', detail: 'Fix the login bug' });
      events['claude-alert']({ kind: 'done', agent: 'Codex', key: 'Codex:b', project: 'Codex · api', detail: 'Update the README' }); }""")
    page.wait_for_timeout(300)
    p = page.evaluate(PILL)
    assert "alert" in p["mode"] and p["agent"] == "claude" and p["key"] == "Claude:a", p
    assert p["mark"] == p["claude"] == p["title"] and p["claude"] != p["codex"], p
    assert p["text"].startswith("Claude finished") and "Fix the login bug" in p["text"] and "Codex" not in p["text"] and "README" not in p["text"], p
    assert p["queue"] == ["Codex:b"] and p["fits"] and p["oneLine"], p
    # the first one gets its short turn, then Codex shows ALONE with its own mark/colour/text
    page.evaluate("() => { state.alert.until = 0; tickClock(); }")
    p = page.evaluate(PILL)
    assert p["agent"] == "codex" and p["key"] == "Codex:b" and p["mark"] == p["codex"] == p["title"], p
    assert p["text"].startswith("Codex finished") and "Update the README" in p["text"] and "Claude" not in p["text"] and "login" not in p["text"], p
    assert p["queue"] == [], p
    # long detail: dropped entirely (no "…"), the line stays inside the pill
    page.evaluate("""() => { events['claude-alert']({ kind: 'done', agent: 'Claude', key: 'Claude:c',
      detail: 'Refactor the whole payment module and add tests for every single edge case we found' }); }""")
    page.wait_for_timeout(200)
    page.evaluate("() => { state.alert.until = 0; tickClock(); }")  # Codex:b's turn ends → Claude:c
    p = page.evaluate(PILL)
    assert p["key"] == "Claude:c" and not p["detail"] and p["text"] == "Claude finished" and p["fits"] and p["oneLine"], p
    assert "…" not in p["text"], p
    # needs-you alert: Codex mark/colour; a same-session update replaces it (no duplicate in the queue)
    page.evaluate("""() => { state.alert.until = 0; tickClock();
      events['claude-alert']({ kind: 'waiting', agent: 'Codex', key: 'Codex:d', message: 'Codex needs your permission to use Bash' }); }""")
    page.wait_for_timeout(200)
    p = page.evaluate(PILL)
    assert p["agent"] == "codex" and p["text"].startswith("Codex needs you") and p["mark"] == p["codex"] and p["fits"], p
    # clearing one session's alert leaves the other's alone (and its colour)
    page.evaluate("""() => {
      events['claude-alert']({ kind: 'waiting', agent: 'Claude', key: 'Claude:e', message: 'Claude needs your permission to use Bash' });
      events['claude-alert']({ kind: 'waiting', agent: 'Codex', key: 'Codex:d', message: 'Codex needs your permission to use Edit' }); }""")
    assert page.evaluate("alertQueue.map(q => q.key)") == ["Claude:e"]
    page.evaluate("() => agentDismiss('Codex:d')")
    p = page.evaluate(PILL)
    assert p["key"] == "Claude:e" and p["agent"] == "claude" and p["mark"] == p["claude"] and "Codex" not in p["text"], p
    page.evaluate("() => agentDismiss('Codex:zzz')")  # someone else's: nothing changes
    assert page.evaluate(PILL)["key"] == "Claude:e"
    # answered in Claude's own window: its "needs you" goes, nothing else is touched
    page.evaluate("""() => { events['claude-alert']({ kind: 'done', agent: 'Codex', key: 'Codex:f', detail: 'Ship it' });
      const row = (key, agent, st) => ({ key, agent, folder: 'x', prompt: 'p', step: '', steps: [], state: st, since: 1, until: 0,
        updated: Date.now(), added: 0, removed: 0, queued: [], hold_until: 0, wake_until: 0, answer: '', tokens: 0, context_max: 0,
        plan_done: 0, plan_total: 0, wait_until: 0 });
      events['agents']([row('Claude:e', 'Claude', 'waiting'), row('Codex:f', 'Codex', 'done')]);
      events['agents']([row('Claude:e', 'Claude', 'working'), row('Codex:f', 'Codex', 'done')]); }""")
    p = page.evaluate(PILL)
    assert p["key"] == "Codex:f" and p["agent"] == "codex" and p["mark"] == p["codex"] and "Ship it" in p["text"], p
    # "finished" leaves after 3.5 s by itself, "needs you" stays its full 5 s
    left = "Math.round((state.alert.until - state.alert.at) / 100)"
    page.evaluate("""() => { alertQueue.length = 0; state.alert = null;
      events['claude-alert']({ kind: 'waiting', agent: 'Claude', key: 'Claude:g', message: 'Claude needs your permission to use Bash' }); }""")
    assert page.evaluate(left) == 50
    page.evaluate("""() => { alertQueue.length = 0; state.alert = null;
      events['claude-alert']({ kind: 'done', agent: 'Codex', key: 'Codex:h', detail: 'x' }); }""")
    assert page.evaluate(left) == 35
    page.wait_for_timeout(3000)
    assert page.evaluate("state.alert !== null")
    page.wait_for_timeout(700)  # no extra second from the once-a-second clock
    assert page.evaluate("state.alert === null")
    page.close()

    # ---- demos × themes ----
    for theme in ["sorbet", "frost", "champagne"]:
        for demo in ["agents-pill-claude", "agents-pill-codex", "agents-pill-long", "agents-pill-both", "agents-wake", "agents-chip", "agents-done", "agents", "agents-held", "agents-empty", "agents-question", "agents-question-ro"]:
            pg = b.new_page(viewport={"width": 700, "height": 300}, device_scale_factor=2)
            pg.on("pageerror", lambda e, d=demo: errors.append(f"{d}: {e}"))
            pg.goto(f"{url}?demo={demo}&theme={theme}")
            pg.wait_for_timeout(700)
            if demo.startswith("agents-pill-"):
                pg.screenshot(path=str(shots / f"{demo}-{theme}.png"), clip={"x": 180, "y": 0, "width": 340, "height": 50})
            elif demo in ("agents-wake", "agents-chip", "agents-question"):
                pg.screenshot(path=str(shots / f"{demo}-{theme}.png"), clip={"x": 60, "y": 0, "width": 580, "height": 230})
            pg.close()
    b.close()

assert not errors, errors
print("agents ok")
