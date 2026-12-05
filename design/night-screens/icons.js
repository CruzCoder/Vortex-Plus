// The launcher's Pixelarticons (MIT, crates/horizon-theme/icons/pixel), turned into symbols so
// a screen can say `<svg class="i"><use href="#i-play"/></svg>`. A build step copies them
// from the crate; this file is generated and only holds the shapes.
(function inject() {
  const ICONS = {
   "archive": {
    "paths": [
     "M3 2h18v2H3zm0 5h18v2H3zM1 4h2v3H1zm20 0h2v3h-2zm-2 5h2v11h-2zM3 9h2v11H3zm2 11h14v2H5zm4-9h6v2H9z"
    ],
    "polygons": [],
    "rects": []
   },
   "arrow-left": {
    "paths": [
     "M20 11v2H4v-2zM8 13v2H6v-2zm2 2v2H8v-2zm2 2v2h-2v-2zm-4-6V9H6v2z",
     "M10 15V7H8v8zm2 2V5h-2v12z"
    ],
    "polygons": [],
    "rects": []
   },
   "book-open": {
    "paths": [
     "M2 3h9v2H2zM0 19h11v2H0zM13 3h9v2h-9zm0 16h11v2H13zM11 5h2v18h-2zM0 5h2v14H0zm22 0h2v14h-2zm-7 2h5v2h-5zm0 4h5v2h-5zm0 4h2v2h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "box": {
    "paths": [
     "M14 4h4v2h-4zm-4-2h4v2h-4zM6 8h4v2H6zm0 10h4v2H6zm4-8h4v2h-4zm0 10h4v2h-4zm4-12h4v2h-4zm0 10h4v2h-4zM6 4h4v2H6zM2 6h4v2H2zm0 10h4v2H2zM18 6h4v2h-4zm0 10h4v2h-4z",
     "M2 6h2v12H2zm18 0h2v12h-2zm-8 6h2v8h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "bug": {
    "paths": [
     "M2 5h2v4H2zm20 0h-2v4h2zM4 9h2v2H4zm16 0h-2v2h2zM2 13h4v2H2zm20 0h-4v2h4zM4 17h2v2H4zm16 0h-2v2h2zM2 19h2v2H2zm20 0h-2v2h2zM6 11h12v2H6z",
     "M6 7h2v12H6zm10 0h2v12h-2zM8 19h8v2H8zM8 5h8v2H8z",
     "M11 15h2v6h-2zM8 1h2v6H8zm6 0h2v6h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "check": {
    "paths": [
     "M10 18H8v-2h2v2Zm-2-2H6v-2h2v2Zm4-2v2h-2v-2h2Zm-6 0H4v-2h2v2Zm8 0h-2v-2h2v2Zm2-2h-2v-2h2v2Zm2-2h-2V8h2v2Zm2-2h-2V6h2v2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "chevron-down": {
    "paths": [
     "M13 16h-2v-2h2v2Zm-2-2H9v-2h2v2Zm4 0h-2v-2h2v2Zm-6-2H7v-2h2v2Zm8 0h-2v-2h2v2ZM7 10H5V8h2v2Zm12 0h-2V8h2v2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "chevron-right": {
    "paths": [
     "M16 13v-2h-2v2h2Zm-2-2V9h-2v2h2Zm0 4v-2h-2v2h2Zm-2-6V7h-2v2h2Zm0 8v-2h-2v2h2ZM10 7V5H8v2h2Zm0 12v-2H8v2h2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "clock": {
    "paths": [
     "M6 2h12v2H6zM2 6h2v12H2zm18 0h2v12h-2zm-2-2h2v2h-2zM4 4h2v2H4zm2 18h12v-2H6zm12-2h2v-2h-2zM4 20h2v-2H4zm7-14h2v7h-2zm2 7h2v2h-2zm2 2h2v2h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "close": {
    "paths": [
     "M7 19H5V17H7V19ZM19 19H17V17H19V19ZM9 15V17H7V15H9ZM17 17H15V15H17V17ZM11 15H9V13H11V15ZM15 15H13V13H15V15ZM13 13H11V11H13V13ZM11 11H9V9H11V11ZM15 11H13V9H15V11ZM9 9H7V7H9V9ZM17 9H15V7H17V9ZM7 7H5V5H7V7ZM19 7H17V5H19V7Z"
    ],
    "polygons": [],
    "rects": []
   },
   "download": {
    "paths": [
     "M21 15v4h-2v-4zm-2 4v2H5v-2zM5 15v4H3v-4zm8-12v14h-2V3z",
     "M7 11v2h10v-2zm2 2v2h2v-2zm4 0v2h2v-2z",
     "M15 11v2h2v-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "external-link": {
    "paths": [
     "M11 5H5v2h6V5ZM5 7H3v12h2V7Zm12 12H5v2h12v-2Zm2-6h-2v6h2v-6Zm-8 0H9v2h2v-2Zm2-2h-2v2h2v-2Zm2-2h-2v2h2V9Zm2-2h-2v2h2V7Zm2-2h-2v2h2V5Zm2-2h-2v8h2V3Z",
     "M21 3h-8v2h8V3Z"
    ],
    "polygons": [],
    "rects": []
   },
   "folder": {
    "paths": [
     "M4 4h6v2H4zm0 14h16v2H4zM20 8h2v10h-2zM2 6h2v12H2zm8 0h10v2H10z"
    ],
    "polygons": [],
    "rects": []
   },
   "gamepad": {
    "paths": [
     "M4 4h16v2H4zm0 14h16v2H4zM2 6h2v12H2zm18 0h2v12h-2zM8 9h2v6H8z",
     "M6 11h6v2H6zm8-2h2v2h-2zm2 4h2v2h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "globe": {
    "paths": [
     "M6 2h12v2H6zm0 18h12v2H6zM4 4h2v2H4zm5 0h2v2H9zm0 14h2v2H9zm4 0h2v2h-2zM7 6h2v12H7zm8 0h2v12h-2zm-2-2h2v2h-2zm7 0h-2v2h2zM2 6h2v12H2zm20 0h-2v12h2zM4 18h2v2H4zm16 0h-2v2h2z",
     "M3 11h18v2H3z"
    ],
    "polygons": [],
    "rects": []
   },
   "heart": {
    "paths": [
     "M13 22h-2v-2h2v2Zm-2-2H9v-2h2v2Zm4 0h-2v-2h2v2Zm-6-2H7v-2h2v2Zm8 0h-2v-2h2v2ZM7 16H5v-2h2v2Zm12 0h-2v-2h2v2ZM5 14H3v-2h2v2Zm16 0h-2v-2h2v2ZM3 12H1V6h2v6Zm20 0h-2V6h2v6ZM13 8h-2V6h2v2ZM5 6H3V4h2v2Zm6 0H9V4h2v2Zm4 0h-2V4h2v2Zm6 0h-2V4h2v2ZM9 4H5V2h4v2Zm10 0h-4V2h4v2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "home": {
    "paths": [
     "M4 20h16v2H4zm16-10h2v10h-2zM2 10h2v10H2zm2-2h2v2H4zm2-2h2v2H6zm2-2h2v2H8zm2-2h4v2h-4zm4 2h2v2h-2zm2 2h2v2h-2zm2 2h2v2h-2zM8 14h2v6H8zm2-2h4v2h-4zm4 2h2v6h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "image": {
    "paths": [
     "M4 2h16v2H4zm0 18h16v2H4zM2 4h2v16H2zm18 0h2v16h-2zm-4 8h2v2h-2zm-2 2h2v2h-2zm4 0h2v2h-2zm-8 0h2v2h-2zm2 2h2v2h-2zm2 2h2v2h-2z",
     "M20 16h2v2h-2zM8 16h2v2H8zm-2 2h2v2H6zM8 6h2v2H8zM6 8h2v2H6zm2 2h2v2H8zm2-2h2v2h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "info-box": {
    "paths": [
     "M4 2h16v2H4zm0 18h16v2H4zM2 4h2v16H2zm18 0h2v16h-2zm-9 5h2V7h-2zm0 8h2v-6h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "message": {
    "paths": [
     "M20 2H4v2h16zm0 14H6v2h14zm2-12h-2v12h2zM4 4H2v18h2zm2 14H4v2h2z"
    ],
    "polygons": [],
    "rects": []
   },
   "monitor": {
    "paths": [
     "M4 2h16v2H4zm0 14h16v2H4zM2 4h2v12H2zm18 0h2v12h-2zm-9 14h2v2h-2zm-3 2h8v2H8z"
    ],
    "polygons": [],
    "rects": []
   },
   "notes": {
    "paths": [
     "M6 8h2v12H6zM2 4h2v12H2zm18 4h2v8h-2zM8 6h12v2H8zM4 2h12v2H4zm14 14h2v2h-2zm-2 2h2v2h-2zm-8 2h8v2H8zm6-6h6v2h-6z",
     "M14 14h2v6h-2zm2-10h2v2h-2zM4 16h2v2H4z"
    ],
    "polygons": [],
    "rects": []
   },
   "package": {
    "paths": [
     "M10 20h4v2h-4zm0-16h4V2h-4zm0 6h4v2h-4zm4 8h4v2h-4zm0-12h4V4h-4zm0 2h4v2h-4zm4 8h4v2h-4zm0-8h4V6h-4zM6 18h4v2H6zM6 6h4V4H6zm0 2h4v2H6zm-4 8h4v2H2zm0-8h4V6H2z",
     "M2 6h2v12H2zm18 0h2v12h-2zm-8 6h2v8h-2zm-2-6h4v2h-4z"
    ],
    "polygons": [],
    "rects": []
   },
   "play": {
    "paths": [
     "M15 11h-2V9h2zm0 4h-2v-2h2zm-2 2h-2v-2h2zm0-8h-2V7h2zm-2-2H9V5h2zM9 21H7V3h2zm6-8h2v-2h-2zm-6 4h2v2H9z"
    ],
    "polygons": [],
    "rects": []
   },
   "plus": {
    "paths": [
     "M13 11h7v2h-7v7h-2v-7H4v-2h7V4h2v7Z"
    ],
    "polygons": [],
    "rects": []
   },
   "reload": {
    "paths": [
     "M16 4h2v6h-2zm-2-2h2v2h-2zm0 2h2v8h-2zM4 8H2v5h2z",
     "M4 6h16v2H4zm4 14H6v-6h2zm2 2H8v-2h2zm0-2H8v-8h2zm10-4h2v-5h-2z",
     "M20 18H4v-2h16z"
    ],
    "polygons": [],
    "rects": []
   },
   "search": {
    "paths": [
     "M22 22h-2v-2h2v2Zm-2-2h-2v-2h2v2Zm-6-2H6v-2h8v2Zm4 0h-2v-2h2v2ZM6 16H4v-2h2v2Zm10 0h-2v-2h2v2ZM4 14H2V6h2v8Zm14 0h-2V6h2v8ZM6 6H4V4h2v2Zm10 0h-2V4h2v2Zm-2-2H6V2h8v2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "server": {
    "paths": [
     "M6 7h4v2H6zm0 8h4v2H6zM2 5h2v14H2zm18 0h2v14h-2zM4 19h16v2H4zM4 3h16v2H4zm0 8h16v2H4z"
    ],
    "polygons": [],
    "rects": []
   },
   "sliders": {
    "paths": [
     "M8 14H7v6H5v-6H2v-2h6v2Zm5 6h-2V10h2v10Zm9-2h-3v2h-2v-2h-1v-2h6v2Zm-3-4h-2V4h2v10ZM7 10H5V4h2v6Zm6-4h2v2H9V6h2V4h2v2Z"
    ],
    "polygons": [],
    "rects": []
   },
   "star": {
    "paths": [
     "M10 1h4v2h-4ZM10 3h4v2h-4ZM8 5h8v2h-8ZM0 7h24v2h-24ZM2 9h20v2h-20ZM4 11h16v2h-16ZM6 13h12v2h-12ZM6 15h12v2h-12ZM4 17h6v2h-6ZM14 17h6v2h-6ZM4 19h4v2h-4ZM16 19h4v2h-4ZM2 21h4v2h-4ZM18 21h4v2h-4Z"
    ],
    "polygons": [],
    "rects": []
   },
   "terminal": {
    "paths": [
     "M4 2h16v2H4zm0 18h16v2H4zM2 4h2v16H2zm18 0h2v16h-2zM6 16h2v2H6zm2-2h2v2H8zm-2-2h2v2H6z"
    ],
    "polygons": [],
    "rects": []
   },
   "trash": {
    "paths": [
     "M18 22H6V20H18V22ZM9 6H15V4H17V6H22V8H20V20H18V8H6V20H4V8H2V6H7V4H9V6ZM15 4H9V2H15V4Z"
    ],
    "polygons": [],
    "rects": []
   },
   "user": {
    "paths": [
     "M9 2h6v2H9zm0 8h6v2H9zm6-6h2v6h-2zM7 4h2v6H7zM4 18h2v4H4zm14 0h2v4h-2zM8 14h8v2H8zm-2 2h2v2H6zm10 0h2v2h-2z"
    ],
    "polygons": [],
    "rects": []
   },
   "zap": {
    "paths": [
     "M4 13h8v6h2v2h-2v2h-2v-8H2v-4h2v2Zm12 6h-2v-2h2v2Zm2-2h-2v-2h2v2Zm2-2h-2v-2h2v2Zm-6-6h8v4h-2v-2h-8V5h-2V3h2V1h2v8Zm-8 2H4V9h2v2Zm2-2H6V7h2v2Zm2-2H8V5h2v2Z"
    ],
    "polygons": [],
    "rects": []
   }
  };
  const ns = "http://www.w3.org/2000/svg";
  const defs = document.createElementNS(ns, "svg");
  defs.setAttribute("aria-hidden", "true");
  defs.style.cssText = "position:absolute;width:0;height:0;overflow:hidden";
  for (const [name, icon] of Object.entries(ICONS)) {
    const symbol = document.createElementNS(ns, "symbol");
    symbol.setAttribute("id", `i-${name}`);
    symbol.setAttribute("viewBox", "0 0 24 24");
    for (const p of icon.paths) {
      const el = document.createElementNS(ns, "path");
      el.setAttribute("d", p);
      symbol.appendChild(el);
    }
    for (const pts of icon.polygons) {
      const el = document.createElementNS(ns, "polygon");
      el.setAttribute("points", pts);
      symbol.appendChild(el);
    }
    for (const attrs of icon.rects) {
      const el = document.createElementNS(ns, "rect");
      for (const m of attrs.matchAll(/([a-z-]+)="([^"]*)"/g)) el.setAttribute(m[1], m[2]);
      symbol.appendChild(el);
    }
    defs.appendChild(symbol);
  }
  document.body.prepend(defs);
})();
