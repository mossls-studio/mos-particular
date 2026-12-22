#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright (C) 2026 MOSSLS

"""End-to-end protocol, math, performance, visual, and CLI test suite for mos_particular."""

from __future__ import annotations

import json
import math
import os
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

MAGIC = "@ec-helper "
EFFECT_ID = "mos.particular"
REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "tests" / "out"
CLI_BIN = Path("/run/media/koggua/43B58C294509EAD9/ruanjian/EffectCraft/effectcraft-cli")


class HelperClient:
    def __init__(self, binary: Path, frames_path: Path, env_extra: dict[str, str] | None = None):
        env = os.environ.copy()
        if env_extra:
            env.update(env_extra)
        self.frames_path = frames_path
        self.proc = subprocess.Popen(
            [str(binary), "--effectcraft-helper"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
            text=True,
            bufsize=1,
        )

    def send(self, obj: dict[str, Any]) -> None:
        assert self.proc.stdin is not None
        self.proc.stdin.write(json.dumps(obj) + "\n")
        self.proc.stdin.flush()

    def recv(self) -> dict[str, Any]:
        assert self.proc.stdout is not None
        while True:
            line = self.proc.stdout.readline()
            if not line:
                err = self.proc.stderr.read() if self.proc.stderr else ""
                raise RuntimeError(f"helper exited unexpectedly; stderr={err!r}")
            if line.startswith(MAGIC):
                return json.loads(line[len(MAGIC) :])

    def hello(self) -> dict[str, Any]:
        self.send({"op": "hello", "version": 1, "frames": str(self.frames_path)})
        msg = self.recv()
        assert msg["op"] == "hello", msg
        assert msg["version"] == 1, msg
        return msg

    def describe(self) -> dict[str, Any]:
        self.send({"op": "describe"})
        msg = self.recv()
        assert msg["op"] == "effects", msg
        return msg

    def ping(self) -> None:
        self.send({"op": "ping"})
        msg = self.recv()
        assert msg["op"] == "pong", msg

    def padding(self, flat: list[float], scale: float = 1.0, layer_size: list[float] | None = None) -> int:
        self.send(
            {
                "op": "padding",
                "effect": EFFECT_ID,
                "instance": 1,
                "time": 0.0,
                "scale": scale,
                "layer_size": layer_size or [640.0, 360.0],
                "flat": flat,
                "texts": [],
            }
        )
        msg = self.recv()
        assert msg["op"] == "padding", msg
        return int(msg["pixels"])

    def render(
        self,
        pixels: bytes,
        width: int,
        height: int,
        flat: list[float],
        t: float = 0.5,
        origin: list[float] | None = None,
        layer_size: list[float] | None = None,
        scale: float = 1.0,
    ) -> tuple[bytes, float]:
        expected = width * height * 4 * 4
        assert len(pixels) == expected, (len(pixels), expected)
        with open(self.frames_path, "r+b") as f:
            f.seek(0)
            f.write(pixels)
            f.flush()
        t0 = time.perf_counter()
        self.send(
            {
                "op": "render",
                "effect": EFFECT_ID,
                "instance": 1,
                "time": t,
                "frame": {
                    "offset": 0,
                    "width": width,
                    "height": height,
                    "origin": origin or [0.0, 0.0],
                    "scale": scale,
                },
                "layer_size": layer_size or [float(width) / scale, float(height) / scale],
                "flat": flat,
                "texts": [],
                "frame_rate": 30.0,
                "frame_range": [0.0, 10.0],
            }
        )
        msg = self.recv()
        dt_ms = (time.perf_counter() - t0) * 1000.0
        assert msg["op"] == "done", msg
        with open(self.frames_path, "rb") as f:
            f.seek(0)
            out = f.read(expected)
        return out, dt_ms

    def close(self) -> None:
        try:
            self.send({"op": "shutdown"})
        except Exception:
            pass
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def flatten_defaults(manifest: dict[str, Any], width: int, height: int, scale: float = 1.0) -> tuple[list[float], dict[str, int]]:
    flat: list[float] = []
    idx: dict[str, int] = {}
    for p in manifest["params"]:
        pid = p["id"]
        ty = p["type"]
        idx[pid] = len(flat)
        if ty in ("slider", "angle", "popup"):
            flat.append(float(p["default"]))
        elif ty == "checkbox":
            flat.append(1.0 if p["default"] else 0.0)
        elif ty == "point":
            dx, dy = p["default"]
            flat.extend([float(dx) * width * scale, float(dy) * height * scale])
        elif ty == "point3":
            dx, dy, dz = p["default"]
            flat.extend([float(dx) * width * scale, float(dy) * height * scale, float(dz)])
        elif ty == "color":
            flat.extend([float(v) for v in p["default"]])
        elif ty == "layer":
            flat.append(-1.0)
        elif ty in ("text", "hidden"):
            pass
        else:
            raise AssertionError(f"Unknown param type: {ty}")
    return flat, idx


def solid_rgba_bytes(width: int, height: int, rgba: tuple[float, float, float, float]) -> bytes:
    px = struct.pack("<4f", *rgba)
    return px * (width * height)


def floats_from_bytes(buf: bytes) -> tuple[float, ...]:
    return struct.unpack(f"<{len(buf) // 4}f", buf)


def check_finite(vals: tuple[float, ...], label: str) -> None:
    for v in vals:
        if not math.isfinite(v):
            raise AssertionError(f"Non-finite value {v} in {label}")


def total_energy(vals: tuple[float, ...]) -> float:
    s = 0.0
    for i in range(0, len(vals), 4):
        s += max(0.0, vals[i]) + max(0.0, vals[i + 1]) + max(0.0, vals[i + 2])
    return s


def centroid_xy(vals: tuple[float, ...], w: int, h: int) -> tuple[float, float]:
    sx = sy = den = 0.0
    for y in range(h):
        row = y * w * 4
        for x in range(w):
            i = row + x * 4
            lum = max(0.0, vals[i]) + max(0.0, vals[i + 1]) + max(0.0, vals[i + 2])
            sx += lum * x
            sy += lum * y
            den += lum
    if den <= 1e-6:
        return (w * 0.5, h * 0.5)
    return (sx / den, sy / den)


def mean_abs_diff(a: tuple[float, ...], b: tuple[float, ...]) -> float:
    return sum(abs(x - y) for x, y in zip(a, b)) / len(a)


def laplacian_energy(vals: tuple[float, ...], w: int, h: int) -> float:
    total = 0.0
    for y in range(1, h - 1):
        for x in range(1, w - 1):
            c = (y * w + x) * 4
            l = (y * w + x - 1) * 4
            r = (y * w + x + 1) * 4
            u = ((y - 1) * w + x) * 4
            d = ((y + 1) * w + x) * 4
            lc = vals[c] + vals[c + 1] + vals[c + 2]
            ll = vals[l] + vals[l + 1] + vals[l + 2]
            lr = vals[r] + vals[r + 1] + vals[r + 2]
            lu = vals[u] + vals[u + 1] + vals[u + 2]
            ld = vals[d] + vals[d + 1] + vals[d + 2]
            lap = 4.0 * lc - (ll + lr + lu + ld)
            total += lap * lap
    return total


def bytes_to_image(buf: bytes, w: int, h: int, on_checker: bool = False) -> Image.Image:
    vals = floats_from_bytes(buf)
    img = Image.new("RGBA", (w, h))
    out = bytearray(w * h * 4)
    for y in range(h):
        for x in range(w):
            i = (y * w + x) * 4
            r, g, b, a = vals[i], vals[i + 1], vals[i + 2], max(0.0, min(1.0, vals[i + 3]))
            if on_checker:
                chk = 0.14 if ((x // 12 + y // 12) % 2 == 0) else 0.24
                cr = min(1.0, max(0.0, r + chk * (1.0 - a)))
                cg = min(1.0, max(0.0, g + chk * (1.0 - a)))
                cb = min(1.0, max(0.0, b + chk * (1.0 - a)))
                out[i] = int(cr * 255.0 + 0.5)
                out[i + 1] = int(cg * 255.0 + 0.5)
                out[i + 2] = int(cb * 255.0 + 0.5)
                out[i + 3] = 255
            else:
                # Display premultiplied over black cleanly
                out[i] = int(max(0.0, min(1.0, r)) * 255.0 + 0.5)
                out[i + 1] = int(max(0.0, min(1.0, g)) * 255.0 + 0.5)
                out[i + 2] = int(max(0.0, min(1.0, b)) * 255.0 + 0.5)
                out[i + 3] = int(a * 255.0 + 0.5)
    img.frombytes(bytes(out))
    return img


def validate_manifest(m: dict[str, Any], lang: str) -> None:
    assert m["api"] == 2, f"{lang}: api={m.get('api')}"
    assert m["id"] == EFFECT_ID, f"{lang}: id={m.get('id')}"
    assert m["name"] == "mos_particular", f"{lang}: name={m.get('name')}"
    assert m["category"] == "MOS 3D", f"{lang}: category={m.get('category')}"
    assert m.get("description"), f"{lang}: missing description"
    seen: set[str] = set()
    for p in m["params"]:
        pid = p["id"]
        assert pid not in seen, f"Duplicate param {pid}"
        seen.add(pid)
        assert p.get("name"), f"{lang}: param {pid} missing name"
        assert p.get("group"), f"{lang}: param {pid} missing group"
        ty = p["type"]
        if ty == "slider":
            assert p["min"] <= p["default"] <= p["max"], f"{pid} default out of range"
            if "sliderMin" in p and "sliderMax" in p:
                assert p["sliderMin"] <= p["sliderMax"], f"{pid} slider range inverted"
        elif ty == "popup":
            opts = p["options"]
            assert isinstance(opts, list) and len(opts) >= 2
            assert isinstance(p["default"], int) and 0 <= p["default"] < len(opts)
        elif ty == "point":
            assert isinstance(p["default"], list) and len(p["default"]) == 2
        elif ty == "point3":
            assert isinstance(p["default"], list) and len(p["default"]) == 3
        elif ty == "color":
            assert isinstance(p["default"], list) and len(p["default"]) == 4


def make_contact_sheet(tiles: list[tuple[str, Image.Image]], out_path: Path) -> None:
    cols = 4
    rows = (len(tiles) + cols - 1) // cols
    tw, th = tiles[0][1].size
    pad = 10
    label_h = 22
    sheet = Image.new("RGB", (cols * (tw + pad) + pad, rows * (th + label_h + pad) + pad), (18, 20, 26))
    draw = ImageDraw.Draw(sheet)
    for idx, (label, img) in enumerate(tiles):
        r = idx // cols
        c = idx % cols
        x = pad + c * (tw + pad)
        y = pad + r * (th + label_h + pad)
        sheet.paste(img.convert("RGB"), (x, y))
        draw.text((x + 4, y + th + 4), label, fill=(225, 230, 240))
    sheet.save(out_path)


def test_e2e_cli(binary: Path) -> None:
    assert CLI_BIN.is_file(), f"Missing CLI binary: {CLI_BIN}"
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_prefix = OUT_DIR / "cli_e2e_black.png"
    out_trans_prefix = OUT_DIR / "cli_e2e_transparent.png"
    for old in OUT_DIR.glob("cli_e2e_*.png"):
        old.unlink()

    env = os.environ.copy()
    env["EFFECTCRAFT_HELPERS"] = "1"
    env["EFFECTCRAFT_HELPER_PATH"] = str(binary)
    env["MOS_LANG"] = "en"

    # Test 1: default solid layer render
    commands_black = [
        {"command": "comp.new", "params": {"name": "ParticularE2E", "width": 640, "height": 360, "frameRate": 30, "duration": 3.0, "background": [0, 0, 0]}},
        {"command": "layer.newSolid", "params": {"name": "Particles", "color": "#05070d", "width": 640, "height": 360}},
        {"command": "effect.apply", "params": {"effect": EFFECT_ID}},
        {"command": "renderQueue.add", "params": {"comp": "ParticularE2E", "format": "png", "channels": "rgba", "timeSpan": "custom", "start": 0.0, "end": 0.1, "output": str(out_prefix)}},
        {"command": "renderQueue.render", "params": {"wait": True}},
    ]
    res = subprocess.run(
        [str(CLI_BIN), "run", "--commands", "-"],
        input="\n".join(json.dumps(c) for c in commands_black) + "\n",
        text=True,
        capture_output=True,
        env=env,
        timeout=90,
    )
    if res.returncode != 0:
        raise AssertionError(f"effectcraft-cli black E2E failed ({res.returncode}):\nSTDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}")

    rendered_black = sorted(OUT_DIR.glob("cli_e2e_black*.png"))
    assert rendered_black, f"No PNG produced; stdout={res.stdout} stderr={res.stderr}"
    img_b = Image.open(rendered_black[0]).convert("RGBA")
    assert img_b.size == (640, 360)
    non_bg = sum(1 for r, g, b, _ in img_b.get_flattened_data() if r > 15 or g > 15 or b > 15)
    assert non_bg > 500, f"Expected visible particles in CLI render, got non_bg={non_bg}"

    # Verify default emitter_pos landed near the horizontal center (320 +/- 50), not top-left corner.
    cx_sum = den = 0.0
    px_b = img_b.load()
    for y in range(360):
        for x in range(640):
            r, g, b, _ = px_b[x, y]
            lum = r + g + b
            if lum > 30:
                cx_sum += lum * x
                den += lum
    cx_mean = cx_sum / max(den, 1.0)
    assert 270.0 <= cx_mean <= 370.0, f"CLI default emitter off-center: cx_mean={cx_mean:.1f}"

    # Test 2: render_on_transparent = true on a solid layer to prove EffectCraft keeps RGB where alpha > 0
    commands_trans = [
        {"command": "comp.new", "params": {"name": "ParticularTrans", "width": 640, "height": 360, "frameRate": 30, "duration": 3.0, "background": [0, 0, 0]}},
        {"command": "layer.newSolid", "params": {"name": "ParticlesT", "color": "#000000", "width": 640, "height": 360}},
        {"command": "effect.apply", "params": {"effect": EFFECT_ID}},
        {"command": "prop.set", "params": {"comp": "ParticularTrans", "layer": "ParticlesT", "path": "effects/#1/Render/render_on_transparent", "value": True}},
        {"command": "renderQueue.add", "params": {"comp": "ParticularTrans", "format": "png", "channels": "rgba", "timeSpan": "custom", "start": 0.0, "end": 0.1, "output": str(out_trans_prefix)}},
        {"command": "renderQueue.render", "params": {"wait": True}},
    ]
    res_t = subprocess.run(
        [str(CLI_BIN), "run", "--commands", "-"],
        input="\n".join(json.dumps(c) for c in commands_trans) + "\n",
        text=True,
        capture_output=True,
        env=env,
        timeout=90,
    )
    if res_t.returncode != 0:
        raise AssertionError(
            f"effectcraft-cli transparent E2E failed ({res_t.returncode}):\nSTDOUT:\n{res_t.stdout}\nSTDERR:\n{res_t.stderr}"
        )
    rendered_t = sorted(OUT_DIR.glob("cli_e2e_transparent*.png"))
    assert rendered_t, f"No transparent PNG produced; stdout={res_t.stdout} stderr={res_t.stderr}"
    img_t = Image.open(rendered_t[0]).convert("RGBA")
    assert img_t.size == (640, 360)
    visible_t = sum(1 for r, g, b, a in img_t.get_flattened_data() if a > 20 and (r > 20 or g > 20 or b > 20))
    transparent_px = sum(1 for _, _, _, a in img_t.get_flattened_data() if a == 0)
    assert visible_t > 300, f"Transparent E2E lost particles (visible_t={visible_t})!"
    assert transparent_px > 50_000, f"Transparent E2E was not transparent (transparent_px={transparent_px})!"
    print(f"[PASS] effectcraft-cli E2E black={rendered_black[0].name} (non_bg={non_bg}) transparent={rendered_t[0].name} (visible={visible_t}, clear={transparent_px})")


def main() -> None:
    if len(sys.argv) < 2:
        print(f"Usage: {sys.argv[0]} <path-to-helper-binary>", file=sys.stderr)
        sys.exit(2)
    binary = Path(sys.argv[1]).resolve()
    assert binary.is_file(), f"Binary not found: {binary}"
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmpdir:
        frames_path = Path(tmpdir) / "frames.bin"
        # Pre-allocate generous buffer for 1920x1080 RGBA f32
        frames_path.write_bytes(b"\x00" * (1920 * 1080 * 4 * 4))

        # 1. zh & en manifest validation
        manifests: dict[str, dict[str, Any]] = {}
        for lang in ("zh", "en"):
            c = HelperClient(binary, frames_path, {"MOS_LANG": lang})
            try:
                hello = c.hello()
                assert hello["name"] == "mos_particular", hello
                desc = c.describe()
                assert len(desc["effects"]) == 1 and not desc["errors"], desc
                entry = desc["effects"][0]
                assert entry["padding"] is False, f"expected padding=false, got {entry['padding']}"
                validate_manifest(entry["manifest"], lang)
                manifests[lang] = entry["manifest"]
                c.ping()
                pad = c.padding(flatten_defaults(entry["manifest"], 640, 360)[0])
                assert pad == 0, f"expected padding 0, got {pad}"
            finally:
                c.close()

        # Cross-check zh vs en param count & popup option lengths
        zp, ep = manifests["zh"]["params"], manifests["en"]["params"]
        assert len(zp) == len(ep) == 43, (len(zp), len(ep))
        ep_by_id = {p["id"]: p for p in ep}
        assert ep_by_id["emitter_pos"]["type"] == "point", ep_by_id["emitter_pos"]
        assert ep_by_id["emitter_z"]["type"] == "slider", ep_by_id["emitter_z"]
        for a, b in zip(zp, ep):
            assert a["id"] == b["id"] and a["type"] == b["type"]
            if a["type"] == "popup":
                assert len(a["options"]) == len(b["options"]), f"popup len mismatch on {a['id']}"
        print(f"[PASS] hello + describe (zh & en) + ping + padding validated ({len(ep)} params)")

        manifest = manifests["en"]
        c = HelperClient(binary, frames_path, {"MOS_LANG": "en"})
        try:
            c.hello()
            w, h = 320, 180
            bg = solid_rgba_bytes(w, h, (0.02, 0.03, 0.06, 1.0))
            base_flat, idx = flatten_defaults(manifest, w, h)
            assert len(base_flat) == 53, f"expected 53 flat slots, got {len(base_flat)}"
            tiles: list[tuple[str, Image.Image]] = []

            # 2. Multi-time determinism
            f_t0, _ = c.render(bg, w, h, base_flat, t=0.0)
            f_t05_a, _ = c.render(bg, w, h, base_flat, t=0.5)
            f_t15, _ = c.render(bg, w, h, base_flat, t=1.5)
            f_t05_b, _ = c.render(bg, w, h, base_flat, t=0.5)
            assert f_t0 != f_t05_a and f_t05_a != f_t15 and f_t0 != f_t15, "Frames at t=0, 0.5, 1.5 must differ"
            assert f_t05_a == f_t05_b, "Scrubbing back to t=0.5 MUST be bit-exact!"
            print("[PASS] Multi-time determinism (t=0.0, 0.5, 1.5 distinct; scrub back bit-exact)")
            tiles.append(("t=0.0 (Point/Glow)", bytes_to_image(f_t0, w, h)))
            tiles.append(("t=0.5 (Point/Glow)", bytes_to_image(f_t05_a, w, h)))
            tiles.append(("t=1.5 (Point/Glow)", bytes_to_image(f_t15, w, h)))

            # 3. Emitter types
            em_names = ["Point", "Box", "Sphere", "Ring"]
            em_bufs = []
            for e_i, ename in enumerate(em_names):
                fl = base_flat.copy()
                fl[idx["emitter_type"]] = float(e_i)
                fl[idx["emitter_size_x"]] = 320.0
                fl[idx["emitter_size_y"]] = 220.0
                fl[idx["emitter_size_z"]] = 200.0
                fl[idx["velocity"]] = 25.0
                fl[idx["gravity"]] = 0.0
                fl[idx["turbulence_affect"]] = 0.0
                fl[idx["particles_per_sec"]] = 260.0
                out, _ = c.render(bg, w, h, fl, t=0.5)
                vals = floats_from_bytes(out)
                check_finite(vals, f"emitter={ename}")
                assert total_energy(vals) > 200.0
                em_bufs.append(vals)
                if e_i > 0:
                    tiles.append((f"Emitter: {ename}", bytes_to_image(out, w, h)))
            for i in range(len(em_bufs)):
                for j in range(i + 1, len(em_bufs)):
                    assert mean_abs_diff(em_bufs[i], em_bufs[j]) > 0.002, f"Emitters {i} and {j} look too similar"
            print("[PASS] All 4 emitter types distinct and finite")

            # 4. Particle types
            pt_names = ["Glow", "HardCircle", "Starburst", "MotionStreak", "Polygon"]
            pt_bufs = []
            for p_i, pname in enumerate(pt_names):
                fl = base_flat.copy()
                fl[idx["particle_type"]] = float(p_i)
                fl[idx["size"]] = 22.0
                fl[idx["velocity"]] = 240.0
                fl[idx["particles_per_sec"]] = 140.0
                out, _ = c.render(bg, w, h, fl, t=0.6)
                vals = floats_from_bytes(out)
                check_finite(vals, f"particle={pname}")
                assert total_energy(vals) > 200.0
                pt_bufs.append(vals)
                tiles.append((f"Type: {pname}", bytes_to_image(out, w, h)))
            for i in range(len(pt_bufs)):
                for j in range(i + 1, len(pt_bufs)):
                    assert mean_abs_diff(pt_bufs[i], pt_bufs[j]) > 0.002, f"Particle types {i} and {j} too similar"
            print("[PASS] All 5 particle types distinct and finite")

            # 5. Physics checks: Gravity, Wind X, Turbulence
            zero_bg = solid_rgba_bytes(w, h, (0.0, 0.0, 0.0, 1.0))
            fl_g0 = base_flat.copy()
            fl_g0[idx["gravity"]] = 0.0
            fl_g0[idx["turbulence_affect"]] = 0.0
            fl_g0[idx["particles_per_sec"]] = 220.0
            out_g0, _ = c.render(zero_bg, w, h, fl_g0, t=0.8)
            v_g0 = floats_from_bytes(out_g0)
            cx0, cy0 = centroid_xy(v_g0, w, h)

            fl_gd = fl_g0.copy()
            fl_gd[idx["gravity"]] = 320.0
            out_gd, _ = c.render(zero_bg, w, h, fl_gd, t=0.8)
            v_gd = floats_from_bytes(out_gd)
            _, cyd = centroid_xy(v_gd, w, h)
            assert cyd > cy0 + 20.0, f"Gravity failed: cy0={cy0:.2f}, cyd={cyd:.2f}"

            fl_wx = fl_g0.copy()
            fl_wx[idx["wind_x"]] = 300.0
            out_wx, _ = c.render(zero_bg, w, h, fl_wx, t=0.8)
            v_wx = floats_from_bytes(out_wx)
            cxw, _ = centroid_xy(v_wx, w, h)
            assert cxw > cx0 + 20.0, f"Wind X failed: cx0={cx0:.2f}, cxw={cxw:.2f}"

            fl_tb = fl_g0.copy()
            fl_tb[idx["turbulence_affect"]] = 260.0
            out_tb, _ = c.render(zero_bg, w, h, fl_tb, t=0.8)
            v_tb = floats_from_bytes(out_tb)
            turb_diff = mean_abs_diff(v_g0, v_tb)
            assert turb_diff > 0.015, f"Turbulence too weak: diff={turb_diff:.5f}"
            tiles.append(("Turbulence=260", bytes_to_image(out_tb, w, h)))
            print(f"[PASS] Physics: gravity dy={cyd - cy0:+.1f}px, wind dx={cxw - cx0:+.1f}px, turb diff={turb_diff:.4f}")

            # 6. DOF blur verification
            fl_dof0 = base_flat.copy()
            fl_dof0[idx["emitter_type"]] = 2.0  # Sphere with depth
            fl_dof0[idx["emitter_size_x"]] = 180.0
            fl_dof0[idx["emitter_size_y"]] = 120.0
            fl_dof0[idx["emitter_size_z"]] = 600.0
            fl_dof0[idx["particle_type"]] = 1.0  # Hard Circle (sharp edges!)
            fl_dof0[idx["size"]] = 16.0
            fl_dof0[idx["gravity"]] = 0.0
            fl_dof0[idx["turbulence_affect"]] = 0.0
            fl_dof0[idx["dof_enable"]] = 0.0
            fl_dof0[idx["dof_aperture"]] = 36.0
            out_sharp, _ = c.render(bg, w, h, fl_dof0, t=0.5)
            v_sharp = floats_from_bytes(out_sharp)

            fl_dof1 = fl_dof0.copy()
            fl_dof1[idx["dof_enable"]] = 1.0
            out_blur, _ = c.render(bg, w, h, fl_dof1, t=0.5)
            v_blur = floats_from_bytes(out_blur)
            lap_sharp = laplacian_energy(v_sharp, w, h)
            lap_blur = laplacian_energy(v_blur, w, h)
            dof_diff = mean_abs_diff(v_sharp, v_blur)
            assert lap_blur < lap_sharp * 0.75, f"DOF did not blur: sharp={lap_sharp:.1f}, blur={lap_blur:.1f}"
            assert dof_diff > 0.01
            tiles.append(("DOF Bokeh On", bytes_to_image(out_blur, w, h)))
            print(f"[PASS] DOF blur: laplacian {lap_sharp:.1f} -> {lap_blur:.1f}, diff={dof_diff:.4f}")

            # 7. Transparent alpha validity for Add / Screen / Normal
            trans_bg = solid_rgba_bytes(w, h, (0.0, 0.0, 0.0, 0.0))
            for b_i, bname in enumerate(["Add", "Screen", "Normal"]):
                fl_tr = base_flat.copy()
                fl_tr[idx["blend_mode"]] = float(b_i)
                fl_tr[idx["render_on_transparent"]] = 1.0
                out_tr, _ = c.render(trans_bg, w, h, fl_tr, t=0.5)
                v_tr = floats_from_bytes(out_tr)
                check_finite(v_tr, f"transparent_{bname}")
                vis = 0
                bad_a = 0
                for i in range(0, len(v_tr), 4):
                    mc = max(v_tr[i], v_tr[i + 1], v_tr[i + 2])
                    if mc > 1e-4:
                        vis += 1
                        if v_tr[i + 3] <= 0.0:
                            bad_a += 1
                assert vis > 500 and bad_a == 0, f"{bname}: vis={vis}, bad_a={bad_a}"
                if b_i == 0:
                    tiles.append(("Transparent Add", bytes_to_image(out_tr, w, h, on_checker=True)))
            print("[PASS] Transparent alpha valid for Add, Screen, Normal (zero discarded RGB)")

            # 8. Camera orbit visual tile
            fl_orb = base_flat.copy()
            fl_orb[idx["emitter_type"]] = 3.0  # Ring
            fl_orb[idx["emitter_size_x"]] = 220.0
            fl_orb[idx["emitter_size_y"]] = 220.0
            fl_orb[idx["camera_orbit_y"]] = 52.0
            fl_orb[idx["camera_orbit_x"]] = 24.0
            fl_orb[idx["particles_per_sec"]] = 260.0
            fl_orb[idx["gravity"]] = 40.0
            out_orb, _ = c.render(bg, w, h, fl_orb, t=0.6)
            tiles.append(("Orbit Ring 3D", bytes_to_image(out_orb, w, h)))

            # 9. mix=0 bit-exact identity
            pattern = struct.pack(
                f"<{w * h * 4}f",
                *[((i * 0.0173) % 1.0) for i in range(w * h * 4)],
            )
            fl_m0 = base_flat.copy()
            fl_m0[idx["mix"]] = 0.0
            out_m0, _ = c.render(pattern, w, h, fl_m0, t=0.7)
            assert out_m0 == pattern, "mix=0 MUST be bit-exact identity"
            print("[PASS] mix=0 bit-exact identity")

            # 10. NaN / Inf pixel buffer safety (note: RFC 8259 JSON forbids bare NaN/Infinity;
            # NaN/Inf parameter sanitization is covered by Rust unit test sanitizes_nan_and_inf_inputs)
            nan_buf = struct.pack("<4f", float("nan"), float("inf"), float("-inf"), float("nan")) * (w * h)
            out_nan, _ = c.render(nan_buf, w, h, base_flat, t=0.5)
            check_finite(floats_from_bytes(out_nan), "nan_inf_safety")
            print("[PASS] NaN/Inf pixel sanitization")

            # 11. 1080p performance benchmark & full-res sample PNG
            fw, fh = 1920, 1080
            fbg = solid_rgba_bytes(fw, fh, (0.015, 0.02, 0.045, 1.0))
            flat_hd, idx_hd = flatten_defaults(manifest, fw, fh)
            flat_hd[idx_hd["particles_per_sec"]] = 260.0
            flat_hd[idx_hd["size"]] = 20.0
            flat_hd[idx_hd["emitter_type"]] = 3.0
            flat_hd[idx_hd["emitter_size_x"]] = 360.0
            flat_hd[idx_hd["emitter_size_y"]] = 240.0
            flat_hd[idx_hd["camera_orbit_y"]] = 25.0
            out_hd, ms_hd = c.render(fbg, fw, fh, flat_hd, t=0.8)
            hd_vals = floats_from_bytes(out_hd)
            check_finite(hd_vals, "1080p_default")
            bytes_to_image(out_hd, fw, fh).save(OUT_DIR / "sample_1080p.png")
            print(f"[PASS] 1080p render: {ms_hd:.1f} ms")

            # Save contact sheet
            sheet_path = OUT_DIR / "contact_sheet.png"
            make_contact_sheet(tiles, sheet_path)
            print(f"[PASS] Saved contact sheet -> {sheet_path}")
        finally:
            c.close()

    # 12. Real effectcraft-cli E2E render
    test_e2e_cli(binary)


if __name__ == "__main__":
    main()
