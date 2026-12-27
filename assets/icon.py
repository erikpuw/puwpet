"""Đổi icon.svg thành icon.ico. Cần Pillow và Microsoft Edge."""
import pathlib, subprocess, tempfile
from PIL import Image

here = pathlib.Path(__file__).parent
edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    page, shot = pathlib.Path(tmp, "icon.html"), pathlib.Path(tmp, "icon.png")
    page.write_text("<style>body{margin:0}svg{width:1024px;display:block}</style>" + (here / "icon.svg").read_text("utf-8"), "utf-8")
    subprocess.run([edge, "--headless", f"--user-data-dir={tmp}/edge", "--default-background-color=00000000",
                    "--window-size=1024,1024", f"--screenshot={shot}", page.as_uri()], check=True, capture_output=True, timeout=40)
    image = Image.open(shot).convert("RGBA")
    assert image.size == (1024, 1024) and image.getpixel((0, 0))[3] == 0
    image.save(here / "icon.ico", sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 256)])
