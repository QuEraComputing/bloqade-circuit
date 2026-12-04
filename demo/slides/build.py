"""Write `ir-design.html`, a slide deck that explains the squin IR with dataflow graphs.

Run `python3 build.py` in this folder. The deck uses the layout, fonts and
colors of the maglev talk. Each graph is an inline SVG that the helpers below
draw, so every slide uses the same node, port and edge shapes.
"""

from pathlib import Path

INK = "#15122E"
MUTED = "#6B6884"
LINE = "#DAD5E8"
PANEL = "#F7F6FA"
ACCENT = "#6D3BD8"
SOFT = "#EFE8FD"
ORANGE = "#E0661F"
RED = "#C2334D"

DEFS = f"""<defs>
<marker id="ink" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 Z" fill="{INK}"/></marker>
<marker id="acc" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 Z" fill="{ACCENT}"/></marker>
<marker id="mut" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 Z" fill="{MUTED}"/></marker>
<marker id="org" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 Z" fill="{ORANGE}"/></marker>
<marker id="red" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 Z" fill="{RED}"/></marker>
</defs>"""


def svg(width, height, body, extra=""):
    """Return an SVG element of the given size that holds `body`.

    The arrow markers live in one shared SVG at the top of the page. A browser
    draws no marker whose definition sits inside a hidden slide.
    """
    return f'<svg viewBox="0 0 {width} {height}" width="{width}" {extra} xmlns="http://www.w3.org/2000/svg">{body}</svg>'


def node(x, y, w, h, text, fill="#FFFFFF", stroke=INK, size=28, color=INK):
    """Draw a box with its top left corner at `x`, `y` and `text` in its center."""
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="2.5"/>'
        f'<text x="{x + w / 2}" y="{y + h / 2}" class="mono" font-size="{size}" fill="{color}" text-anchor="middle" dominant-baseline="central">{text}</text>'
    )


def panel(x, y, w, h, fill=PANEL, stroke=LINE, dash=""):
    """Draw the rounded background of a graph or a block."""
    dashed = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="24" fill="{fill}" stroke="{stroke}" stroke-width="2.5"{dashed}/>'


def edge(points, kind="wire"):
    """Draw a polyline through `points` in the style of `kind`.

    A wire is a solid ink line. A classical value is a dashed purple line. A
    step of control is a muted line. A rejected read is a red line.
    """
    styles = {
        "wire": (INK, "3", "", "ink"),
        "classical": (ACCENT, "3", "9 7", "acc"),
        "control": (MUTED, "2.5", "", "mut"),
        "bad": (RED, "3", "9 7", "red"),
    }
    color, width, dash, marker = styles[kind]
    path = " ".join(f"{x},{y}" for x, y in points)
    dashed = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<polyline points="{path}" fill="none" stroke="{color}" stroke-width="{width}"{dashed} marker-end="url(#{marker})"/>'


def port(x, y, capture=False):
    """Draw a graph port on the border of a panel. A capture port is a hollow purple circle."""
    if capture:
        return f'<circle cx="{x}" cy="{y}" r="10" fill="#FFFFFF" stroke="{ACCENT}" stroke-width="3"/>'
    return f'<circle cx="{x}" cy="{y}" r="10" fill="{INK}"/>'


def tag(x, y, text, color=MUTED, size=22, anchor="middle"):
    """Write a small monospace name, such as the SSA name of an edge."""
    return f'<text x="{x}" y="{y}" class="mono" font-size="{size}" fill="{color}" text-anchor="{anchor}">{text}</text>'


def word(x, y, text, color=INK, size=30, anchor="middle", weight=500):
    """Write a word in the heading font."""
    return f'<text x="{x}" y="{y}" class="grot" font-size="{size}" font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{text}</text>'


def kernel():
    """Draw the correction kernel as one graph whose `if` node owns two arm graphs."""
    a, b = 160, 360
    body = panel(10, 40, 1000, 460)
    body += word(40, 26, "^main", MUTED, 28, "start")
    body += node(50, a - 36, 130, 72, "alloc") + node(50, b - 36, 130, 72, "alloc")
    body += node(250, a - 36, 90, 72, "h")
    body += node(410, a - 50, 110, b - a + 100, "cx")
    body += node(590, a - 36, 160, 72, "measure", size=24)
    body += node(800, a - 36, 160, 72, "is_one", size=24)
    body += node(800, b - 50, 160, 100, "if", fill="#FFF1E8", stroke=ORANGE)
    body += edge([(180, a), (248, a)]) + edge([(340, a), (408, a)]) + edge([(520, a), (588, a)])
    body += edge([(180, b), (408, b)]) + edge([(520, b), (798, b)])
    body += edge([(750, a), (798, a)], "classical")
    body += edge([(880, a + 36), (880, b - 52)], "classical")
    arms = panel(1090, 40, 420, 200, fill="#FFF8F3", stroke=ORANGE) + panel(1090, 300, 420, 200, fill="#FFF8F3", stroke=ORANGE)
    arms += word(1110, 26, "^fix", MUTED, 26, "start") + word(1110, 286, "^keep", MUTED, 26, "start")
    arms += port(1090, 140) + port(1510, 140) + port(1090, 400) + port(1510, 400)
    arms += node(1250, 104, 100, 72, "x") + edge([(1100, 140), (1248, 140)]) + edge([(1350, 140), (1498, 140)])
    arms += edge([(1100, 400), (1498, 400)])
    body += arms
    body += edge([(960, b - 20), (1020, b - 20), (1020, 140), (1080, 140)], "control")
    body += edge([(960, b + 20), (1050, b + 20), (1050, 400), (1080, 400)], "control")
    return f"""<div class="center">{svg(1540, 520, body)}</div>
<div class="result" data-step="1">The kernel is one graph. Gates, measurements and control flow are its nodes, and an <code>if</code> owns one graph for each arm.</div>"""


def wires():
    """Follow two qubits through their wires, from `alloc` to `free`."""
    a, b = 230, 450
    body = node(20, a - 36, 150, 72, "alloc") + node(20, b - 36, 150, 72, "alloc")
    body += node(330, a - 36, 120, 72, "h")
    body += node(610, a - 50, 130, b - a + 100, "cx")
    body += node(900, a - 36, 160, 72, "measure", size=26)
    body += node(1260, a - 36, 130, 72, "free") + node(1260, b - 36, 130, 72, "free")
    body += node(1260, 30, 170, 72, "is_zero", size=26)
    body += edge([(170, a), (328, a)]) + tag(250, a - 14, "%a0")
    body += edge([(450, a), (608, a)]) + tag(530, a - 14, "%a1")
    body += edge([(170, b), (608, b)]) + tag(390, b - 14, "%b0")
    body += edge([(740, a), (898, a)]) + tag(820, a - 14, "%a2")
    body += edge([(740, b), (1258, b)]) + tag(1000, b - 14, "%b1")
    body += edge([(1060, a), (1258, a)]) + tag(1160, a - 14, "%a3")
    body += edge([(1060, a - 24), (1110, a - 24), (1110, 66), (1258, 66)], "classical") + tag(1180, 54, "%r", ACCENT)
    return f"""<div class="center">{svg(1440, 520, body)}</div>
<div class="result" data-step="1">Each wire has one producer and one user, so the wires of a qubit spell out the order of its gates.</div>"""


def region():
    """Draw the graph of the RUS loop with its edge ports and its yields."""
    q, a, t = 180, 380, 490
    body = panel(150, 90, 700, 540, fill="#FFF8F3", stroke=ORANGE)
    for y, name, kind in ((q, "%d", "wire"), (t, "%t", "classical")):
        body += tag(60, y + 8, name, INK, 24, "start") + edge([(100, y), (138, y)], kind) + port(150, y)
    body += node(190, a - 36, 100, 72, "alloc", size=24)
    body += node(310, a - 36, 70, 72, "h", size=24)
    body += node(400, a - 36, 80, 72, "rz", size=24)
    body += edge([(290, a), (308, a)]) + edge([(380, a), (398, a)])
    body += edge([(160, t), (440, t), (440, a + 38)], "classical")
    body += edge([(440, t), (538, t)], "classical")
    body += node(540, t - 30, 90, 60, "mul", size=24)
    body += node(540, q - 40, 90, a - q + 80, "cx")
    body += edge([(160, q), (538, q)]) + edge([(480, a), (538, a)])
    body += node(660, a - 36, 160, 72, "measure", size=22)
    body += edge([(630, a), (658, a)])
    body += node(680, 250, 140, 56, "is_zero", size=22)
    body += edge([(740, a - 38), (740, 308)], "classical")
    body += edge([(630, q), (838, q)]) + edge([(820, 278), (838, 278)], "classical") + edge([(630, t), (838, t)], "classical")
    for y, name, color in ((q, "%d3", INK), (278, "%done", ACCENT), (t, "%t2", ACCENT)):
        body += port(850, y) + tag(870, y + 8, name, color, 24, "start")
    code = """<pre class="code"><span class="hl">%d2, %t1 =</span>
  <span class="hl">while (%d1, %theta)</span>
  <span class="kw">do digraph</span> ^attempt(
    %d: Wire, %t: Float) {
    %anc0 = alloc;
    %a1 = h %anc0;
    %a2 = rz(%t) %a1;
    %d3, %a3 = cx %d, %a2;
    %a4, %r = measure %a3;
    free %a4;
    %done = is_zero %r;
    %t2 = mul %t, %two;
    <span class="kw">yield</span> %done, %d3, %t2;
  } -> Wire, Float;</pre>"""
    return f'<div class="example">{code}{svg(1000, 650, body)}</div>'

def isolated():
    """Compare a graph that reads an outer value with one that captures it."""
    def side(captured):
        body = panel(60, 120, 620, 300, fill="#FFF8F3", stroke=ORANGE)
        body += tag(370, 50, "%t = mul ...", INK, 26)
        body += node(300, 240, 140, 80, "rz")
        body += edge([(40, 280), (298, 280)]) + edge([(440, 280), (700, 280)])
        if captured:
            body += port(370, 120, capture=True)
            body += edge([(370, 62), (370, 108)], "classical")
            body += edge([(370, 132), (370, 238)], "classical")
            body += tag(390, 180, "%angle", ACCENT, 22, "start")
        else:
            body += edge([(370, 62), (370, 238)], "bad")
            body += f'<path d="M346 104 L394 152 M394 104 L346 152" stroke="{RED}" stroke-width="5"/>'
        return svg(740, 440, body)

    return f"""<div class="duo">
  <figure>{side(False)}<figcaption>The verifier rejects a node that reads <code>%t</code> straight from the outer graph.</figcaption></figure>
  <figure>{side(True)}<figcaption>The graph declares <code>%t</code> as a capture and reads it through a port.</figcaption></figure>
</div>
<div class="result" data-step="1">Every input of a graph enters at a port, so a rewrite of the graph never looks outside it.</div>"""


def loop():
    """Draw the `while` loop as a do-while: run the graph, then test the stop flag."""
    body = node(4, 270, 260, 80, "(%d1, %theta)", size=24)
    body += edge([(264, 310), (378, 310)])
    body += panel(380, 140, 560, 340, fill="#FFF8F3", stroke=ORANGE)
    body += tag(410, 186, "^attempt(%d, %t)", INK, 26, "start")
    for i, text in enumerate(["%anc0 = alloc", "... measure %a3", "%t2 = mul %t, %two"]):
        body += tag(430, 250 + i * 50, text, MUTED, 24, "start")
    body += tag(410, 448, "yield %done, %d3, %t2", ACCENT, 24, "start")
    body += edge([(940, 310), (1058, 310)])
    body += f'<path d="M1150 220 L1240 310 L1150 400 L1060 310 Z" fill="#FFFFFF" stroke="{INK}" stroke-width="2.5"/>'
    body += tag(1150, 318, "%done", ACCENT, 26)
    body += edge([(1150, 220), (1150, 60), (660, 60), (660, 138)], "control")
    body += word(1170, 140, "false", MUTED, 26, "start") + tag(900, 48, "next run: %d3, %t2", MUTED, 22)
    body += edge([(1240, 310), (1358, 310)], "control") + word(1300, 296, "true", MUTED, 26)
    body += node(1360, 270, 236, 80, "(%d2, %t1)", size=24)
    return f"""<div class="center">{svg(1600, 500, body)}</div>
<div class="result" data-step="1">The graph runs at least once. Its first yield is the stop flag, and the rest carry the values into the next run.</div>"""


def register(x, y, lent=None):
    """Draw a register of three qubits. A lent element shows as a dashed hole."""
    out = ""
    for i in range(3):
        dash = ' stroke-dasharray="6 5"' if i == lent else ""
        fill = "#FFFFFF" if i == lent else SOFT
        out += f'<rect x="{x + i * 46}" y="{y}" width="40" height="40" rx="6" fill="{fill}" stroke="{ACCENT}" stroke-width="2.5"{dash}/>'
    return out


def lending():
    """Follow one element of a register through `borrow`, a gate and `release`."""
    top, mid, low = 90, 230, 370
    body = register(0, top - 20) + tag(70, top - 36, "%r", INK, 24)
    body += edge([(140, top), (288, top)])
    body += node(290, top - 36, 150, low - top + 72, "borrow %k", size=24)
    body += edge([(440, top), (1078, top)], "wire") + register(700, top - 64, lent=1) + tag(850, top - 36, "lent=1", MUTED, 22, "start")
    body += edge([(440, mid), (1078, mid)], "classical") + tag(760, mid - 14, "%s: Slot", ACCENT, 24)
    body += edge([(440, low), (638, low)]) + tag(540, low - 14, "%a0", MUTED, 24)
    body += node(640, low - 36, 160, 72, "h", size=26)
    body += edge([(800, low), (1078, low)]) + tag(940, low - 14, "%a1", MUTED, 24)
    body += node(1080, top - 36, 150, low - top + 72, "release", size=24)
    body += edge([(1230, mid), (1378, mid)]) + register(1380, mid - 20) + tag(1450, mid - 36, "%r2", INK, 24)
    return f"""<div class="center">{svg(1540, 440, body)}</div>
<div class="result" data-step="1">The slot names the empty element, and <code>release</code> fills that element with the wire again.</div>"""


def rules():
    """List the local rules of the verifier."""
    items = [
        ("Scope", "A graph reads only its ports, its captures and its own nodes, and it has no cycle."),
        ("SingleUse", "Each wire, register and slot has exactly one user in its graph."),
        ("Capture", "A capture holds a classical value, and the kernel graph has no capture."),
        ("Type", "Each operand and each result has the type its statement expects."),
    ]
    rows = "".join(f"<div><code>{name}</code><span>{text}</span></div>" for name, text in items)
    return f"""<div class="rules">{rows}</div>
<div class="result" data-step="1">Each rule reads one graph at a time. Borrow checking across loops and registers is left to Kirin.</div>"""


def pipeline():
    """Show the stages from the program text to the two emit targets."""
    stages = [(".kirin text", ""), ("parse", ""), ("verify", ""), ("address analysis", ""), ("rewrite", "cancel, merge, fold")]
    cells = ""
    for i, (name, sub) in enumerate(stages):
        if i:
            cells += '<div class="arrow"><svg viewBox="0 0 44 20"><path d="M2 10 H34" stroke="#15122E" stroke-width="3"/><path d="M32 3 L42 10 L32 17 Z" fill="#15122E"/></svg></div>'
        small = f"<i>{sub}</i>" if sub else ""
        cells += f'<div class="stage">{name}{small}</div>'
    cells += '<div class="arrow"><svg viewBox="0 0 44 20"><path d="M2 10 H34" stroke="#15122E" stroke-width="3"/><path d="M32 3 L42 10 L32 17 Z" fill="#15122E"/></svg></div>'
    cells += '<div class="targets"><div class="stage hot">ppvm</div><div class="stage">Graphviz</div></div>'
    return f'<div class="flow">{cells}</div>'


def operation():
    """Show one statement struct and every trait that gives it a meaning in the compiler."""
    groups = [
        ("derive", SOFT, ACCENT, [
            ("Dialect", "operands, results, bodies"),
            ("HasParser", "parses measure %q"),
            ("PrettyPrint", "prints %q1, %r = measure %q"),
        ]),
        ("verifier and passes", "#FFFFFF", INK, [
            ("Threads", "%q continues as %q1"),
            ("Typed", "Wire and MeasurementResult types"),
        ]),
        ("Interpretable<_, Key>", "#FFF1E8", ORANGE, [
            ("ForwardEval", "address analysis"),
            ("EmitPpvm", "circuit.measure"),
            ("EmitDot", "a measure node"),
        ]),
    ]
    body = ""
    y = 0
    rows = []
    for label, fill, stroke, items in groups:
        body += word(330, y + 30, label, stroke, 26, "start", 600)
        y += 46
        for name, example in items:
            body += node(330, y, 250, 50, name, fill=fill, stroke=stroke, size=24)
            body += tag(610, y + 33, example, MUTED, 22, "start")
            rows.append(y + 25)
            y += 62
        y += 10
    middle = (rows[0] + rows[-1]) / 2
    body += node(0, middle - 40, 200, 80, "Measure", fill=SOFT, stroke=ACCENT, size=30)
    body += f'<path d="M200 {middle} H260 M260 {rows[0]} V{rows[-1]}" stroke="{MUTED}" stroke-width="2.5" fill="none"/>'
    for row in rows:
        body += edge([(260, row), (328, row)], "control")
    code = """<pre class="code"><span class="cm">/// Measure the qubit of `wire`,</span>
<span class="cm">/// and keep the qubit.</span>
#[derive(<span class="hl">Dialect, HasParser,</span>
         <span class="hl">PrettyPrint</span>)]
#[kirin(type = SquinType)]
#[chumsky(format =
  <span class="kw">"$measure {wire}"</span>)]
pub struct Measure {
    pub wire: SSAValue,
    #[kirin(type = SquinType::Wire)]
    pub wire_out: ResultValue,
    #[kirin(type =
      SquinType::MeasurementResult)]
    pub result: ResultValue,
}</pre>"""
    return f'<div class="operation">{code}{svg(1000, y, body)}</div>'


SLIDES = [
    ("", '<h1>Squin on Kirin</h1><p class="subtitle">Every body is a <b>dataflow graph</b></p><p class="author">Nathaniel Tornow</p>'),
    ("Design", "<h2>One kind of body</h2>" + kernel()),
    ("Design", "<h2>A wire is used once</h2>" + wires()),
    ("Design", "<h2>Graphs are isolated from above</h2>" + isolated()),
    ("Design", "<h2>One struct per statement, one trait per meaning</h2>" + operation()),
    ("Control flow", "<h2>A loop owns a graph</h2>" + region()),
    ("Control flow", "<h2>The while loop</h2>" + loop()),
    ("Control flow", "<h2>A register lends one element at a time</h2>" + lending()),
    ("Checks", "<h2>The verifier checks each graph</h2>" + rules()),
    ("Pipeline", "<h2>From text to machine</h2>" + pipeline()),
]

STYLE = """
:root { --ink: #15122E; --muted: #6B6884; --line: #DAD5E8; --panel: #F7F6FA; --accent: #6D3BD8; --soft: #EFE8FD; }
* { box-sizing: border-box; margin: 0; padding: 0; }
html, body { height: 100%; background: #FFFFFF; overflow: hidden; }
body { display: flex; align-items: center; justify-content: center; font-family: Inter, Arial, sans-serif; color: var(--ink); }
.slide { display: none; width: 1920px; height: 1080px; padding: 96px 112px 150px; position: relative; flex-direction: column; gap: 44px; transform-origin: center; flex: none; }
.slide.active { display: flex; animation: fade-in 0.25s ease-out both; }
@keyframes fade-in { from { opacity: 0; } to { opacity: 1; } }
h2 { font-family: "Space Grotesk", Arial, sans-serif; font-weight: 500; font-size: 64px; letter-spacing: -1px; }
.slide > h2 + * { margin-top: auto; }
.slide > :nth-last-child(2) { margin-bottom: auto; }
.mono, code, pre { font-family: "JetBrains Mono", monospace; font-variant-ligatures: none; }
.grot { font-family: "Space Grotesk", Arial, sans-serif; }
code { color: var(--accent); }
figure { display: flex; flex-direction: column; align-items: center; gap: 22px; }
figcaption { font-size: 28px; color: var(--muted); text-align: center; max-width: 760px; line-height: 1.35; }
.center { display: flex; justify-content: center; }
.duo { display: grid; grid-template-columns: 1fr 1fr; gap: 56px; align-items: start; }
.duo svg { width: 100%; height: auto; }
.example { display: grid; grid-template-columns: minmax(0, 1fr) 1020px; gap: 48px; align-items: center; }
pre.code { font-size: 25px; line-height: 1.6; background: var(--panel); border: 1px solid var(--line); border-radius: 14px; padding: 30px 34px; white-space: pre; }
pre .kw { color: var(--accent); font-weight: 600; }
pre .hl { background: var(--soft); border-radius: 4px; }
pre .cm { color: #8A8799; }
.operation { display: grid; grid-template-columns: minmax(0, 1fr) 1000px; gap: 56px; align-items: center; }
.operation pre.code { font-size: 23px; line-height: 1.5; }
.operation svg { width: 1000px; height: auto; max-height: 740px; }
.slide.dense { padding-top: 72px; gap: 28px; }
.result { border-left: 10px solid var(--accent); background: #F6F2FE; border-radius: 0 14px 14px 0; padding: 22px 36px; font-family: "Space Grotesk", Arial, sans-serif; font-size: 34px; font-weight: 500; }
.rules { display: grid; grid-template-columns: 1fr 1fr; gap: 22px 64px; }
.rules div { display: grid; grid-template-columns: 220px 1fr; gap: 24px; align-items: baseline; border-bottom: 2px solid var(--line); padding-bottom: 18px; }
.rules code { font-size: 28px; font-weight: 600; }
.rules span { font-size: 28px; line-height: 1.35; }
.flow { display: flex; align-items: center; justify-content: center; gap: 0; }
.flow .stage { min-width: 210px; height: 140px; border: 2px solid var(--ink); border-radius: 14px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; padding: 0 20px; font-family: "Space Grotesk", Arial, sans-serif; font-size: 32px; font-weight: 500; text-align: center; }
.flow .stage i { font-style: normal; font-family: Inter, Arial, sans-serif; font-size: 20px; color: var(--muted); }
.flow .arrow { width: 72px; display: flex; justify-content: center; }
.flow .arrow svg { width: 44px; height: 20px; }
.flow .targets { display: flex; flex-direction: column; gap: 18px; }
.flow .targets .stage { height: 84px; }
.flow .stage.hot { border-color: var(--accent); background: var(--soft); color: var(--accent); }
.steps3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 32px; }
.steps3 svg { width: 100%; height: auto; }
.title { justify-content: center; align-items: center; text-align: center; gap: 40px; }
.slide.title > * { margin: 0; }
.title h1 { font-family: "Space Grotesk", Arial, sans-serif; font-weight: 500; font-size: 180px; line-height: 1; letter-spacing: -6px; }
.title .subtitle { font-size: 52px; }
.title .subtitle b { font-weight: 600; color: var(--accent); }
.title .author { font-size: 30px; color: var(--muted); }
.foot { position: absolute; left: 112px; right: 112px; bottom: 40px; display: flex; justify-content: space-between; font-size: 22px; color: var(--muted); }
.foot .chapter { font-weight: 600; letter-spacing: 2px; text-transform: uppercase; }
[data-step] { transition: opacity 0.3s ease; }
[data-step].hidden { opacity: 0; }
@media print { html, body { overflow: visible; height: auto; display: block; } .slide { display: flex !important; transform: none !important; page-break-after: always; } [data-step].hidden { opacity: 1; } }
"""

SCRIPT = """
// The deck shows one slide at a time. Each key press reveals the next build step of the slide,
// then moves to the next slide. A URL such as ir-design.html#3.1 opens slide 3 at build step 1.
const slides = [...document.querySelectorAll(".slide")];
slides.forEach((slide, number) => {
  if (!slide.dataset.chapter) return;
  const foot = document.createElement("div");
  foot.className = "foot";
  foot.innerHTML = `<span class="chapter">${slide.dataset.chapter}</span><span>${number + 1}</span>`;
  slide.appendChild(foot);
});
let index = 0;
let step = 0;
const steps = (slide) => Math.max(0, ...[...slide.querySelectorAll("[data-step]")].map((part) => Number(part.dataset.step)));
function show() {
  slides.forEach((slide, number) => slide.classList.toggle("active", number === index));
  slides[index].querySelectorAll("[data-step]").forEach((part) => part.classList.toggle("hidden", Number(part.dataset.step) > step));
  history.replaceState(null, "", `#${index + 1}.${step}`);
}
function next() {
  if (step < steps(slides[index])) step += 1;
  else if (index < slides.length - 1) { index += 1; step = 0; }
  show();
}
function previous() {
  if (step > 0) step -= 1;
  else if (index > 0) { index -= 1; step = steps(slides[index]); }
  show();
}
function fit() {
  const scale = Math.min(window.innerWidth / 1920, window.innerHeight / 1080);
  slides.forEach((slide) => { slide.style.transform = `scale(${scale})`; });
}
document.addEventListener("keydown", (event) => {
  if (["ArrowRight", " ", "PageDown"].includes(event.key)) next();
  if (["ArrowLeft", "PageUp"].includes(event.key)) previous();
});
document.addEventListener("click", next);
window.addEventListener("resize", fit);
const [slideNumber, stepNumber] = location.hash.slice(1).split(".").map(Number);
if (slideNumber) { index = Math.min(slides.length, slideNumber) - 1; step = stepNumber || 0; }
fit();
show();
"""


def main():
    sections = []
    for chapter, content in SLIDES:
        kind = "slide" if chapter else "slide title"
        data = f' data-chapter="{chapter}"' if chapter else ""
        sections.append(f'<section class="{kind}"{data}>\n{content}\n</section>')
    html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Squin IR design</title>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;500;600&family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;600&display=swap">
<style>{STYLE}</style>
</head>
<body>
<svg width="0" height="0" style="position: absolute" aria-hidden="true">{DEFS}</svg>
{chr(10).join(sections)}
<script>{SCRIPT}</script>
</body>
</html>
"""
    Path(__file__).with_name("ir-design.html").write_text(html)


if __name__ == "__main__":
    main()
