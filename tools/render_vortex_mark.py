#!/usr/bin/env python3
"""Vortex's icons, rendered from the brand sheet.

This used to draw the varsity V in code (three grown masks: stroke, white inset, black letter) for
`packaging/android/res/drawable-nodpi/*.png`. The mark is now the sheet's rainbow V with its plus,
so the icons are cut from the sheet itself by `tools/render_vortex_logo.py`, and this file is kept
as the name older notes point at.

    python3 tools/render_vortex_mark.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import render_vortex_logo  # noqa: E402

if __name__ == "__main__":
    render_vortex_logo.main()
