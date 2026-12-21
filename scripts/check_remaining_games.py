#!/usr/bin/env python3
"""Run the opt-in debug UI checks with a separate save for every game."""
import json
import os
from pathlib import Path
import signal
import subprocess
import struct
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / os.environ.get("MAGNET_QA_OUTPUT", "output/remaining-games-check-wide" if os.environ.get("MAGNET_QA_SIZE") else "output/remaining-games-check")
GAMES = ["train", "gold", "descent", "island", "cloudbridge", "freebuild", "ball", "tetris", "fire",
         "detective", "farm", "tank", "sky", "bubble", "bomber", "fruit",
         "fortune", "slots", "arcade", "fishing", "honey", "snake", "mines",
         "sokoban", "lightpath", "garden", "courier", "restaurant", "math",
         "piano", "shooter", "mushroom", "moon", "classic2048",
         "klotski", "sudoku", "magic-square", "breakout", "elements", "rabbit"]


def require_offscreen_qa():
    # This runner has no desktop-window mode. The application independently
    # verifies that Winit is absent before it starts the synthetic QA session.
    if os.environ.get("MAGNET_QA_SHOW_WINDOW"):
        raise SystemExit("Windowed game QA is not supported; use the isolated offscreen runner.")


def convert_termination_to_cleanup(signal_number, _frame):
    # Raise in the main thread so run()'s finally block terminates and reaps
    # the exact game child before the runner exits.
    raise KeyboardInterrupt(f"received signal {signal_number}")


def run(game):
    # Keep the safe-mode guard here as well as in __main__ for imported calls.
    require_offscreen_qa()
    folder = OUT / game
    folder.mkdir(parents=True, exist_ok=True)
    # A fresh profile avoids silently changing any real player's progress.
    saved = folder / ("save-" + str(time.time_ns()))
    saved.mkdir()
    env = os.environ.copy()
    capture_size = env.get("MAGNET_QA_SIZE", "960x540")
    env.update(MAGNET_START_GAME=game, MAGNET_PHONE_PREVIEW="1", MAGNET_QA="1",
               MAGNET_OFFSCREEN_CAPTURE="1", MAGNET_OFFSCREEN_QA="1",
               MAGNET_CAPTURE_SIZE=capture_size,
               MAGNET_CAPTURE=str(folder / "capture.png"), MAGNET_SAVE_DIR=str(saved))
    began_wall = time.time()
    began = time.monotonic()
    with (folder / "run.log").open("w") as log:
        process = subprocess.Popen([str(ROOT / "target/debug/magnet-island")],
                                   cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            timeout = 180 if game == "rabbit" else 150 if game == "cloudbridge" or (
                game == "island" and (
                    env.get("MAGNET_QA_PUZZLE_CAMPAIGN")
                    or env.get("MAGNET_QA_PUZZLE_ADDED")
                )
            ) else 50
            code = process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            code = "timeout"
        finally:
            # Reap only the exact offscreen game child if this runner is interrupted.
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
    report = folder / "result.json"
    # A crash must not inherit a successful report from an earlier run.
    fresh_report = report.exists() and report.stat().st_mtime >= began_wall
    try:
        data = json.loads(report.read_text()) if fresh_report else {}
    except (OSError, json.JSONDecodeError):
        data = {}
    png = folder / "initial.png"
    dimensions = struct.unpack(">II", png.read_bytes()[16:24]) if png.exists() and png.stat().st_mtime >= began_wall else None
    aspect_ok = True
    if os.environ.get("MAGNET_QA_SIZE"):
        width, height = map(int, os.environ["MAGNET_QA_SIZE"].split("x"))
        aspect_ok = dimensions is not None and abs(dimensions[0] / dimensions[1] - width / height) < 0.01
    result = {"game": game, "title": data.get("game"), "exit": code,
              "passed": code == 0 and not data.get("failed", True) and data.get("completed", False) and dimensions is not None and aspect_ok,
              "dimensions": dimensions, "aspect_ok": aspect_ok,
              "seconds": round(time.monotonic() - began, 1), "save": str(saved.relative_to(ROOT)),
              "checks": sum("check" in r for r in data.get("records", []))}
    print(json.dumps(result, ensure_ascii=False), flush=True)
    return result


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, convert_termination_to_cleanup)
    if hasattr(signal, "SIGHUP"):
        signal.signal(signal.SIGHUP, convert_termination_to_cleanup)
    require_offscreen_qa()
    OUT.mkdir(parents=True, exist_ok=True)
    selected = sys.argv[1:] or GAMES
    assert all(g in GAMES for g in selected)
    summary_path = OUT / "summary.json"
    results = json.loads(summary_path.read_text()) if summary_path.exists() else []
    order = {game: index for index, game in enumerate(GAMES)}
    for game in selected:
        result = run(game)
        results = [r for r in results if r["game"] != game] + [result]
        results.sort(key=lambda r: order[r["game"]])
        summary_path.write_text(json.dumps(results, ensure_ascii=False, indent=2))
    sys.exit(0 if all(r["passed"] for r in results if r["game"] in selected) else 1)
