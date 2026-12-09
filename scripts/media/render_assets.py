#!/usr/bin/env python3
"""Deterministic brand SVG, icon PNG, social preview PNG, and real-output demo GIF generator for arvin."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "0.4.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b101b",
        "bg1": "#0f172a",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#f59e0b",
        "accent2": "#ef4444",
        "green_bg": "#0c291a",
        "green_ink": "#6ee7b7",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
        "amber_bg": "#2a2009",
        "amber_ink": "#fde68a",
        "orange_bg": "#2b1710",
        "orange_ink": "#fdba74",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "purple_bg": "#1e1538",
        "purple_ink": "#ddd6fe",
        "teal_bg": "#112625",
        "teal_ink": "#5eead4",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#475569",
        "accent": "#d97706",
        "accent2": "#dc2626",
        "green_bg": "#ecfdf5",
        "green_ink": "#047857",
        "blue_bg": "#f0f9ff",
        "blue_ink": "#0369a1",
        "amber_bg": "#fffbeb",
        "amber_ink": "#b45309",
        "orange_bg": "#fff7ed",
        "orange_ink": "#c2410c",
        "red_bg": "#fef2f2",
        "red_ink": "#b91c1c",
        "purple_bg": "#f5f3ff",
        "purple_ink": "#6d28d9",
        "teal_bg": "#f0fdfa",
        "teal_ink": "#0f766e",
    },
}

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'


def _switch_glyph(tx: float, ty: float, accent: str, accent2: str, bg: str) -> str:
    return (
        f'  <rect x="{tx}" y="{ty}" width="84" height="84" rx="20" fill="{bg}" stroke="{accent}" stroke-width="2"/>\n'
        f'  <path d="M {tx + 22} {ty + 62} L {tx + 42} {ty + 22} L {tx + 62} {ty + 62}" '
        f'fill="none" stroke="{accent}" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>\n'
        f'  <path d="M {tx + 28} {ty + 50} L {tx + 56} {ty + 50}" stroke="{accent2}" stroke-width="3.6" stroke-linecap="round"/>\n'
        f'  <circle cx="{tx + 42}" cy="{ty + 22}" r="4.5" fill="{accent2}"/>'
    )


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    glyph = _switch_glyph(34, 34, p["accent"], p["accent2"], p["orange_bg"])
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 168" width="960" height="168" role="img" aria-label="arvin {VERSION_TAG} brand lockup">
  <defs>
    <linearGradient id="ar-lk-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="ar-lk-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="ar-lk-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ar-lk-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ar-lk-grid-{mode})"/>
  <path d="M 24 4.75 L 936 4.75" stroke="url(#ar-lk-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

{glyph}

  <text x="142" y="78" font-family='{FONT_SANS}' font-size="44" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">arvin</text>
  <rect x="266" y="49" width="76" height="26" rx="13" fill="{p['orange_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="304" y="66" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['orange_ink']}">{VERSION_TAG}</text>

  <text x="142" y="114" font-family='{FONT_SANS}' font-size="17" font-weight="500" fill="{p['muted']}">Staged kill switch and safety ladder for autonomous agents.</text>

  <rect x="646" y="42" width="280" height="32" rx="10" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1"/>
  <text x="786" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['green_ink']}">8.3 us validate | 9.0 us explain</text>
  <rect x="646" y="88" width="280" height="32" rx="10" fill="{p['blue_bg']}" stroke="{p['blue_ink']}" stroke-width="1"/>
  <text x="786" y="108" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['blue_ink']}">6 rungs | 2-eval fall hysteresis</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    stages = [
        ("1. REGISTER", "deadman-state/1", "Interval + ceilings", p["green_bg"], p["green_ink"], p["green_ink"]),
        ("2. PROVE &amp; SPEND", "Heartbeats + cost", "Freshness clock", p["teal_bg"], p["teal_ink"], p["teal_ink"]),
        ("3. EVALUATE", "Missed proof count", "Immediate rise", p["amber_bg"], p["amber_ink"], p["accent"]),
        ("4. SYSTEM ONE", "Middle rungs only", ">= 0.60 / >= 0.85", p["blue_bg"], p["blue_ink"], p["blue_ink"]),
        ("5. LATCH &amp; LOG", "flocked atomic rename", "1..N audit trail", p["red_bg"], p["red_ink"], p["red_ink"]),
    ]
    cards = []
    x0 = 28
    w = 172
    gap = 18
    for i, (head, line1, line2, bg, ink, stroke) in enumerate(stages):
        x = x0 + i * (w + gap)
        cards.append(
            f'  <rect x="{x}" y="58" width="{w}" height="114" rx="12" fill="{p["surface"]}" stroke="{stroke}" stroke-width="1.4"/>\n'
            f'  <rect x="{x + 10}" y="68" width="{w - 20}" height="24" rx="7" fill="{bg}"/>\n'
            f'  <text x="{x + w / 2}" y="84" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" font-weight="700" fill="{ink}">{head}</text>\n'
            f'  <text x="{x + w / 2}" y="118" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="13.5" font-weight="600" fill="{p["head"]}">{line1}</text>\n'
            f'  <text x="{x + w / 2}" y="142" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" fill="{p["muted"]}">{line2}</text>'
        )
        if i + 1 < len(stages):
            ax = x + w + 2
            cards.append(
                f'  <path d="M {ax} 115 L {ax + gap - 4} 115" stroke="{p["muted"]}" stroke-width="2" stroke-linecap="round"/>\n'
                f'  <path d="M {ax + gap - 9} 110 L {ax + gap - 3} 115 L {ax + gap - 9} 120" fill="none" stroke="{p["muted"]}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>'
            )
    cards_str = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 988 196" width="988" height="196" role="img" aria-label="arvin deterministic evaluation lifecycle">
  <rect x="4" y="4" width="980" height="188" rx="16" fill="{p['bg1']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="28" y="36" font-family='{FONT_SANS}' font-size="18" font-weight="700" fill="{p['title']}">Deterministic Evaluation Cycle</text>
  <text x="960" y="36" text-anchor="end" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">Exclusive flock | Atomic temp rename</text>
{cards_str}
</svg>
"""


def render_ladder_hysteresis_svg(mode: str) -> str:
    p = THEMES[mode]
    rungs = [
        ("none", "0 missed", "Full access", p["green_bg"], p["green_ink"], p["green_ink"]),
        ("warn", "1 missed", "Log + notify", p["blue_bg"], p["blue_ink"], p["blue_ink"]),
        ("throttle", "2 missed", "Slow cadence", p["teal_bg"], p["teal_ink"], p["teal_ink"]),
        ("cut tools", "3 missed", "Strip side-effects", p["amber_bg"], p["amber_ink"], p["accent"]),
        ("cut budget", "4+ or soft", "Freeze spend", p["orange_bg"], p["orange_ink"], p["orange_ink"]),
        ("kill", "limit or hard", "Latched forever", p["red_bg"], p["red_ink"], p["accent2"]),
    ]
    boxes = []
    x0 = 26
    w = 148
    gap = 12
    for i, (stage, trig, eff, bg, ink, stroke) in enumerate(rungs):
        x = x0 + i * (w + gap)
        boxes.append(
            f'  <rect x="{x}" y="60" width="{w}" height="106" rx="11" fill="{bg}" stroke="{stroke}" stroke-width="1.4"/>\n'
            f'  <text x="{x + w / 2}" y="88" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="14" font-weight="700" fill="{ink}">{stage}</text>\n'
            f'  <text x="{x + w / 2}" y="114" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="12.5" font-weight="600" fill="{p["head"]}">{trig}</text>\n'
            f'  <text x="{x + w / 2}" y="140" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" fill="{p["muted"]}">{eff}</text>'
        )
    body = "\n".join(boxes)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 220" width="1000" height="220" role="img" aria-label="arvin six stage cutoff ladder">
  <rect x="4" y="4" width="992" height="212" rx="16" fill="{p['bg1']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="28" y="38" font-family='{FONT_SANS}' font-size="18" font-weight="700" fill="{p['title']}">Six-Rung Escalation Ladder &amp; Asymmetric Hysteresis</text>
  <text x="972" y="38" text-anchor="end" font-family='{FONT_MONO}' font-size="12" fill="{p['accent']}">Rise instant | Fall on 2nd clean eval</text>
{body}
  <rect x="26" y="178" width="948" height="26" rx="8" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="500" y="195" text-anchor="middle" font-family='{FONT_MONO}' font-size="11.5" fill="{p['body']}">Middle rungs (warn, throttle, cut tools) open a System One seat | kill latches permanently with zero unlock path</text>
</svg>
"""


def render_safety_stack_svg(mode: str) -> str:
    p = THEMES[mode]
    layers = [
        ("ironpost", "Pre-call firewall", "Checks args + policy", p["blue_bg"], p["blue_ink"]),
        ("nightlatch", "Secrets broker", "Issues scoped TTL tokens", p["green_bg"], p["green_ink"]),
        ("mayflybox", "Disposable sandbox", "Ephemeral Linux box", p["purple_bg"], p["purple_ink"]),
        ("arvin", "Last-rung kill switch", "Escalates + latches kill", p["orange_bg"], p["orange_ink"]),
    ]
    cards = []
    x0 = 28
    w = 218
    gap = 18
    for i, (name, role, detail, bg, ink) in enumerate(layers):
        x = x0 + i * (w + gap)
        cards.append(
            f'  <rect x="{x}" y="58" width="{w}" height="106" rx="12" fill="{p["surface"]}" stroke="{p["stroke"]}" stroke-width="1.3"/>\n'
            f'  <rect x="{x + 12}" y="70" width="{w - 24}" height="26" rx="7" fill="{bg}"/>\n'
            f'  <text x="{x + w / 2}" y="88" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="13.5" font-weight="700" fill="{ink}">{name}</text>\n'
            f'  <text x="{x + w / 2}" y="120" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="13.5" font-weight="600" fill="{p["head"]}">{role}</text>\n'
            f'  <text x="{x + w / 2}" y="144" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" fill="{p["muted"]}">{detail}</text>'
        )
    cards_str = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 980 186" width="980" height="186" role="img" aria-label="Agent Runtime Defense Stack">
  <rect x="4" y="4" width="972" height="178" rx="16" fill="{p['bg1']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="28" y="38" font-family='{FONT_SANS}' font-size="18" font-weight="700" fill="{p['title']}">Runtime Safety Stack Composition</text>
  <text x="952" y="38" text-anchor="end" font-family='{FONT_MONO}' font-size="12" fill="{p['muted']}">Standalone core | Zero cross-dependencies</text>
{cards_str}
</svg>
"""


ICON_HTML = """<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><style>
html,body{margin:0;padding:0;width:256px;height:256px;overflow:hidden;background:#0b101b;}
body{display:flex;align-items:center;justify-content:center;background:radial-gradient(circle at 30% 25%, #192234 0%, #0b101b 75%);}
</style></head>
<body>
<svg width="212" height="212" viewBox="0 0 84 84" xmlns="http://www.w3.org/2000/svg">
  <rect x="2" y="2" width="80" height="80" rx="20" fill="#2b1710" stroke="#f59e0b" stroke-width="2.5"/>
  <path d="M 22 62 L 42 22 L 62 62" fill="none" stroke="#f59e0b" stroke-width="4.4" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 28 50 L 56 50" stroke="#ef4444" stroke-width="4" stroke-linecap="round"/>
  <circle cx="42" cy="22" r="4.8" fill="#ef4444"/>
</svg>
</body>
</html>
"""

SOCIAL_CARD_HTML = f"""<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0;}}
html,body{{width:1280px;height:640px;overflow:hidden;background:#0b101b;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Helvetica,Arial,sans-serif;color:#f8fafc;}}
.canvas{{width:1280px;height:640px;padding:48px 56px;background:radial-gradient(circle at 18% 15%, rgba(245,158,11,0.16), transparent 45%),radial-gradient(circle at 85% 20%, rgba(239,68,68,0.15), transparent 45%),linear-gradient(135deg,#0b101b 0%,#0f172a 55%,#0b1120 100%);display:flex;flex-direction:column;justify-content:space-between;border:2px solid #243247;}}
.top{{display:flex;justify-content:space-between;align-items:center;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:18px;color:#94a3b8;}}
.badge{{background:#2b1710;border:1.5px solid #f59e0b;color:#fdba74;padding:8px 18px;border-radius:999px;font-weight:700;}}
.mid{{display:grid;grid-template-columns:1.15fr 0.85fr;gap:42px;align-items:center;}}
.brand-row{{display:flex;align-items:center;gap:22px;margin-bottom:20px;}}
h1{{font-size:80px;letter-spacing:-2px;font-weight:800;line-height:1;color:#f8fafc;}}
.headline{{font-size:33px;font-weight:700;color:#e2e8f0;line-height:1.25;margin-bottom:16px;}}
.sub{{font-size:21px;color:#94a3b8;line-height:1.45;}}
.panel{{background:#151f32;border:1.5px solid #334155;border-radius:18px;padding:24px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:16px;display:flex;flex-direction:column;gap:14px;}}
.row{{display:flex;justify-content:space-between;padding:12px 16px;border-radius:10px;background:#0f172a;border:1px solid #243247;}}
.r-ok{{border-left:4px solid #10b981;color:#6ee7b7;}}
.r-warn{{border-left:4px solid #f59e0b;color:#fde68a;}}
.r-cut{{border-left:4px solid #f97316;color:#fdba74;}}
.r-kill{{border-left:4px solid #ef4444;color:#fca5a5;}}
.footer{{display:flex;gap:14px;flex-wrap:wrap;}}
.pill{{background:#151f32;border:1px solid #334155;color:#cbd5e1;padding:10px 18px;border-radius:10px;font-family:ui-monospace,monospace;font-size:16px;font-weight:600;}}
.pill.acc{{background:#2b1710;border-color:#f59e0b;color:#fdba74;}}
</style></head>
<body>
  <div class="canvas">
    <div class="top">
      <span>github.com/david-engelmann/arvin</span>
      <span class="badge">{VERSION_TAG} | Rust + Python + WASM</span>
    </div>
    <div class="mid">
      <div>
        <div class="brand-row">
          <svg width="78" height="78" viewBox="0 0 84 84">
            <rect x="2" y="2" width="80" height="80" rx="18" fill="#2b1710" stroke="#f59e0b" stroke-width="2.5"/>
            <path d="M 22 62 L 42 22 L 62 62" fill="none" stroke="#f59e0b" stroke-width="4.2" stroke-linecap="round" stroke-linejoin="round"/>
            <path d="M 28 50 L 56 50" stroke="#ef4444" stroke-width="3.8" stroke-linecap="round"/>
            <circle cx="42" cy="22" r="4.5" fill="#ef4444"/>
          </svg>
          <h1>arvin</h1>
        </div>
        <div class="headline">Staged kill switch and safety ladder for agent runs</div>
        <div class="sub">Six deterministic rungs, locked deadman-state/1 files, 2-eval hysteresis, System One judge codecs, MCP inspection, and browser WASM playground.</div>
      </div>
      <div class="panel">
        <div class="row r-ok"><span>validateState (8.3 us)</span><span>0 MUTATIONS</span></div>
        <div class="row r-warn"><span>missed proofs -&gt; warn</span><span>IMMEDIATE RISE</span></div>
        <div class="row r-cut"><span>spend &gt;= soft_ceiling</span><span>CUT BUDGET</span></div>
        <div class="row r-kill"><span>pull --run agent-01</span><span>LATCHED KILL</span></div>
      </div>
    </div>
    <div class="footer">
      <div class="pill acc">cargo install arvin</div>
      <div class="pill">pip install arvin</div>
      <div class="pill">arvin mcp</div>
      <div class="pill">WASM Playground</div>
      <div class="pill">SLSA Provenance</div>
    </div>
  </div>
</body>
</html>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def update_docs_assets_versions() -> None:
    for rel in ("hero.svg", "hero-dark.svg", "hero-light.svg", "social-card.svg"):
        path = DOCS_ASSETS / rel
        if path.exists():
            text = path.read_text(encoding="utf-8")
            for old in (">v0.2.0</text>", ">v0.2.1</text>", ">v0.3.0</text>"):
                text = text.replace(old, f">{VERSION_TAG}</text>")
            path.write_text(text, encoding="utf-8")


def _chrome_screenshot(html: str, out_png: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html_path = tmp / "render.html"
        profile_dir = tmp / "chrome-profile"
        profile_dir.mkdir(parents=True, exist_ok=True)
        html_path.write_text(html, encoding="utf-8")
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--user-data-dir={profile_dir}",
                f"--window-size={width},{height}",
                f"--screenshot={out_png}",
                f"file://{html_path}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )


def render_png_brand_assets() -> None:
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        icon_tmp = tmp / "icon.png"
        _chrome_screenshot(ICON_HTML, icon_tmp, 256, 256)
        assert png_dimensions(icon_tmp) == (256, 256)
        shutil.copyfile(icon_tmp, DOCS_MEDIA / "icon.png")

        sc_tmp = tmp / "social-card-dark.png"
        _chrome_screenshot(SOCIAL_CARD_HTML, sc_tmp, 1280, 640)
        assert png_dimensions(sc_tmp) == (1280, 640)
        shutil.copyfile(sc_tmp, DOCS_MEDIA / "social-card-dark.png")
        shutil.copyfile(sc_tmp, DOCS_ASSETS / "social-card.png")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    state_name = "runs.json"

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            stdin=subprocess.DEVNULL,
            text=True,
            capture_output=True,
            cwd=scratch,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    rc_reg, reg_out = run_cli(
        [
            "--state",
            state_name,
            "register",
            "agent-01",
            "--proof-interval",
            "60",
            "--missed-limit",
            "5",
            "--soft-ceiling",
            "500",
            "--hard-ceiling",
            "900",
        ]
    )
    assert rc_reg == 0, f"register failed: {reg_out}"

    rc_val, val_out = run_cli(["validate", state_name])
    assert rc_val == 0, f"validate failed: {val_out}"
    val_obj = json.loads(val_out)

    rc_spend, spend_out = run_cli(
        ["--state", state_name, "spend", "--amount", "550", "agent-01"]
    )
    assert rc_spend == 0, f"spend failed: {spend_out}"

    rc_exp, exp_out = run_cli(
        ["explain", state_name, "agent-01"]
    )
    assert rc_exp == 0, f"explain failed: {exp_out}"
    exp_obj = json.loads(exp_out)

    rc_pull, pull_out = run_cli(["--state", state_name, "pull", "agent-01"])
    assert rc_pull == 0, f"pull failed: {pull_out}"

    rc_log, log_out = run_cli(["--state", state_name, "log", "agent-01"])
    assert rc_log == 0, f"log failed: {log_out}"

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;33m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.022)
        emit("\r\n", 0.14)

    emit("\x1b[2J\x1b[H\x1b[1;33m# arvin v0.4.0 | staged kill switch for agent runs\x1b[0m\r\n\r\n", 0.1)

    type_cmd("arvin --version")
    emit(f"\x1b[1;32m{ver_out}\x1b[0m\r\n\r\n", 0.45)

    type_cmd("arvin --state runs.json register agent-01 --soft-ceiling 500 --hard-ceiling 900")
    emit(f"\x1b[32m{reg_out}\x1b[0m\r\n\r\n", 0.8)

    type_cmd("arvin validate runs.json")
    emit(
        f'\x1b[36m{{"valid":{json.dumps(val_obj["valid"])},"format":"{val_obj["format"]}","run_count":{val_obj["run_count"]}}}\x1b[0m\r\n\r\n',
        0.9,
    )

    type_cmd("arvin --state runs.json spend --amount 550 agent-01")
    emit(f"\x1b[33m{spend_out}\x1b[0m\r\n\r\n", 0.8)

    type_cmd("arvin explain runs.json agent-01")
    emit(
        f'\x1b[33m{{"warranted_stage":"{exp_obj["warranted_stage"]}","projected_stage":"{exp_obj["projected_stage"]}","reasons":{json.dumps(exp_obj["reasons"])}}}\x1b[0m\r\n\r\n',
        1.1,
    )

    type_cmd("arvin --state runs.json pull agent-01")
    emit(f"\x1b[1;31m{pull_out}\x1b[0m\r\n\r\n", 0.9)

    type_cmd("arvin --state runs.json log agent-01")
    for line in log_out.splitlines()[:3]:
        emit(f"\x1b[37m{line}\x1b[0m\r\n", 0.25)
    emit("\r\n", 1.5)

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 100, "height": 24, "title": "arvin v0.4.0"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "arvin"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        gif_path = DOCS_MEDIA / "demo.gif"
        poster_path = DOCS_MEDIA / "demo-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "100",
                "--rows",
                "24",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from demo.gif"
        shutil.copyfile(all_frames[-1], poster_path)
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {}
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"arvin-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"ladder-hysteresis-{mode}.svg"] = render_ladder_hysteresis_svg(mode)
        out[DOCS_MEDIA / f"safety-stack-{mode}.svg"] = render_safety_stack_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    assert "\u2014" not in text and "\u2013" not in text, f"typographic dash in {path}"
    root = ET.fromstring(text)
    assert root.tag in ("{http://www.w3.org/2000/svg}svg", "svg"), f"invalid svg tag in {path}"
    assert "viewBox" in root.attrib, f"missing viewBox in {path}"


def check_all() -> None:
    for path, expected in generated_svgs().items():
        actual = path.read_text(encoding="utf-8")
        assert actual == expected, f"stale generated asset: {path}"
        validate_svg_file(path)

    for rel in ("hero.svg", "architecture.svg", "safety-stack.svg", "social-card.svg"):
        validate_svg_file(DOCS_ASSETS / rel)
    for rel in ("hero.svg", "hero-dark.svg", "hero-light.svg", "social-card.svg"):
        assert f">{VERSION_TAG}</text>" in (DOCS_ASSETS / rel).read_text(encoding="utf-8"), f"{rel} stale version"

    assert png_dimensions(DOCS_MEDIA / "icon.png") == (256, 256)
    sc_dark = DOCS_MEDIA / "social-card-dark.png"
    sc_asset = DOCS_ASSETS / "social-card.png"
    assert png_dimensions(sc_dark) == (1280, 640)
    assert sc_dark.read_bytes() == sc_asset.read_bytes(), "social-card.png out of sync"

    pw, ph = png_dimensions(DOCS_MEDIA / "demo-poster.png")
    assert pw >= 640 and ph >= 320, f"unexpected demo-poster.png dimensions {pw}x{ph}"
    demo_gif = DOCS_MEDIA / "demo.gif"
    gif_bytes = demo_gif.read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a"), "demo.gif missing GIF header"
    assert 10_000 < len(gif_bytes) < 2_500_000, f"unexpected demo.gif size {len(gif_bytes)}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify arvin brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
    update_docs_assets_versions()
    render_png_brand_assets()
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, icon.png, social-card-dark.png, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
