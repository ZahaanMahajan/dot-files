import os
import re
import tempfile
from contextlib import suppress
from typing import Any

from kittens.tui.handler import result_handler
from kitty.constants import config_dir
from kitty.fast_data_types import get_options, global_font_size, os_window_font_size
from kitty.options.types import defaults

FONT_SIZE_LINE_RE = re.compile(r"^\s*font_size\s+([0-9]+(?:\.[0-9]+)?)\b")


def _kitty_conf_path() -> str:
    return os.path.join(config_dir, "kitty.conf")


def _font_conf_path() -> str:
    return os.path.join(config_dir, "font.conf")


def _read_default_font_size() -> float:
    default_size = float(defaults.font_size)
    try:
        with open(_kitty_conf_path(), encoding="utf-8", errors="replace") as f:
            for line in f:
                stripped = line.strip()
                if not stripped or stripped.startswith("#"):
                    continue
                match = FONT_SIZE_LINE_RE.match(stripped)
                if match:
                    default_size = float(match.group(1))
    except OSError:
        pass
    return default_size


def _format_size(size: float) -> str:
    if abs(size - round(size, 1)) < 1e-6:
        return f"{size:.1f}"
    return f"{size:.2f}".rstrip("0").rstrip(".")


def _current_live_size(boss: Any, target_window_id: int) -> float:
    window = boss.window_id_map.get(target_window_id) or boss.active_window
    if window is not None:
        win_size = os_window_font_size(window.os_window_id)
        if win_size:
            return float(win_size)
    return float(global_font_size() or get_options().font_size)


def _persist_font_size(size: float, default_size: float) -> None:
    path = _font_conf_path()
    if abs(size - default_size) < 1e-6:
        with suppress(FileNotFoundError):
            os.remove(path)
        return

    os.makedirs(config_dir, exist_ok=True)
    content = (
        "# Persisted by font_size.py — updated via Ctrl+= / Ctrl+- / Ctrl+0\n"
        f"font_size {_format_size(size)}\n"
    )
    fd, tmp_path = tempfile.mkstemp(
        dir=config_dir, prefix=".font.", suffix=".conf"
    )
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(content)
        os.replace(tmp_path, path)
    except Exception:
        with suppress(OSError):
            os.remove(tmp_path)
        raise


def main(args: list[str]) -> str:
    return ""


@result_handler(no_ui=True)
def handle_result(
    args: list[str], answer: str, target_window_id: int, boss: Any
) -> str:
    op_arg = args[1].strip() if len(args) > 1 else "get"
    if not op_arg:
        op_arg = "get"
    default_size = _read_default_font_size()

    if op_arg == "get":
        return _format_size(_current_live_size(boss, target_window_id))

    if op_arg == "sync":
        live_size = _current_live_size(boss, target_window_id)
        _persist_font_size(live_size, default_size)
        return _format_size(live_size)

    if op_arg in ("0", "reset"):
        get_options().font_size = default_size
        boss.change_font_size(True, None, default_size)
        _persist_font_size(default_size, default_size)
        return _format_size(default_size)

    if op_arg[0] in ("+", "-", "*", "/"):
        op = op_arg[0]
        amt = float(op_arg[1:])
        boss.change_font_size(True, op, amt)
    else:
        amt = float(op_arg)
        boss.change_font_size(True, None, amt)

    new_size = _current_live_size(boss, target_window_id)
    _persist_font_size(new_size, default_size)
    return _format_size(new_size)
