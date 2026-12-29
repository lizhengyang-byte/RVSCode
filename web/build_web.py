#!/usr/bin/env python3
"""把 web/ 源码与 wasm 打包为单文件 html（离线双击即可打开）。"""
import base64, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
wasm = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target/wasm32-unknown-unknown/release/rvscode_wasm.wasm")
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(HERE, "rvscode-web.html")

html = open(os.path.join(HERE, "index.html"), encoding="utf-8").read()
css = open(os.path.join(HERE, "style.css"), encoding="utf-8").read()
js = open(os.path.join(HERE, "app.js"), encoding="utf-8").read()
b64 = base64.b64encode(open(wasm, "rb").read()).decode()
html = html.replace('<link rel="stylesheet" href="style.css">', "<style>\n" + css + "\n</style>")
html = html.replace("/*__WASM_B64__*/", "window.RVSCode_WASM_B64=\"" + b64 + "\";")
html = html.replace('<script src="app.js"></script>', "<script>\n" + js + "\n</script>")
open(out, "w", encoding="utf-8").write(html)
print(f"built {out} ({len(html)} bytes, wasm {len(b64)} b64 chars)")
