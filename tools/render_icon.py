#!/usr/bin/env python3
"""Vortex+'s launcher icon.

The icon is the brand sheet's rainbow V and its plus on the sheet's own black plate:
`tools/render_vortex_logo.py` cuts every size of it from `docs/media/brand/vortex-launcher-plus.png`
(the app icon, the drawer's mipmaps, the Discord card's picture and the launcher's own logo
assets). This file stays as the one-line entry point older notes point at.

    python3 tools/render_icon.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import render_vortex_logo  # noqa: E402

if __name__ == "__main__":
    render_vortex_logo.main()
