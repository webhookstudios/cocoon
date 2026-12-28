#!/usr/bin/env python3
"""Draws the app's icons as Android vector files: Phosphor shapes (the same set the desktop
Cocoon uses, MIT licensed) and the Cocoon mark from the desktop app's icon. Needs fontTools."""
import glob, os, re
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../app/src/main/res/drawable")
KIT = sorted(glob.glob(os.path.expanduser("~/.cargo/registry/src/*/egui-phosphor-0.15.0")))[-1]

REGULAR = """FILE_VIDEO FILE_AUDIO IMAGE FILE_PDF FILE_TEXT FILE_XLS FILE_PPT FILE PLUS X GEAR_SIX ARROW_LEFT
SHARE_NETWORK FOLDER_SIMPLE CHECK_CIRCLE WARNING_CIRCLE INFO ARROW_SQUARE_OUT TRASH CARET_DOWN STOP DESKTOP
DEVICE_MOBILE PALETTE CHECK ARROWS_CLOCKWISE FILE_ARROW_UP DOWNLOAD_SIMPLE CIRCLE_NOTCH SCISSORS""".split()
FILL = "CHECK_CIRCLE".split()

VECTOR = """<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="{size}dp" android:height="{size}dp" android:viewportWidth="{box}" android:viewportHeight="{box}">
{body}
</vector>
"""

def save(name, size, box, body):
    with open(os.path.join(OUT, name + ".xml"), "w") as f:
        f.write(VECTOR.format(size=size, box=box, body=body))

def path(d, color, indent="    "):
    return f'{indent}<path android:fillColor="{color}" android:pathData="{d}" />'

codes = dict(re.findall(r'pub const (\w+): &str = "\\u\{(\w+)\}"', open(KIT + "/src/variants/codepoints.rs").read()))
os.makedirs(OUT, exist_ok=True)
for font, names, tail in [("Phosphor.ttf", REGULAR, ""), ("Phosphor-Fill.ttf", FILL, "_fill")]:
    t = TTFont(f"{KIT}/res/{font}")
    glyphs, cmap, top = t.getGlyphSet(), t.getBestCmap(), t["hhea"].ascent
    for n in names:
        g = cmap[int(codes[n], 16)]
        pen = SVGPathPen(glyphs, ntos=lambda v: f"{v:.0f}")
        # Fonts measure up from the baseline, screens down from the top.
        glyphs[g].draw(TransformPen(pen, (1, 0, 0, -1, (1024 - glyphs[g].width) / 2, top)))
        save("ph_" + n.lower() + tail, 24, 1024, path(pen.getCommands(), "#FFFFFFFF"))

# The Cocoon mark (cocoon-rs/packaging/linux/io.github.webhookstudios.Cocoon.svg): two pages,
# lines of text on the front one, and an arrow turning from one into the other.
def rrect(x, y, w, h, r):
    return (f"M{x + r},{y}H{x + w - r}A{r},{r} 0 0 1 {x + w},{y + r}V{y + h - r}A{r},{r} 0 0 1 {x + w - r},{y + h}"
            f"H{x + r}A{r},{r} 0 0 1 {x},{y + h - r}V{y + r}A{r},{r} 0 0 1 {x + r},{y}Z")

def mark(back, front, lines, arrow, i=8):
    sp = " " * i
    out = [path(rrect(276, 236, 300, 384, 40), back, sp), path(rrect(448, 404, 300, 384, 40), front, sp)]
    if lines:
        for d in (rrect(508, 500, 180, 30, 15), rrect(508, 572, 180, 30, 15), rrect(508, 644, 120, 30, 15)):
            out.append(path(d, lines, sp))
    out.append(f'{sp}<path android:strokeColor="{arrow}" android:strokeWidth="40" android:strokeLineCap="round" android:pathData="M644,236C724,242 774,294 780,364" />')
    out.append(f'{sp}<path android:fillColor="{arrow}" android:strokeColor="{arrow}" android:strokeWidth="12" android:strokeLineJoin="round" android:pathData="M730,344L780,410L830,344Z" />')
    return "\n".join(out)

CX, CY = 553, 512
def group(scale, middle, body):
    return (f'    <group android:scaleX="{scale}" android:scaleY="{scale}" android:translateX="{middle - CX * scale:.3f}" '
            f'android:translateY="{middle - CY * scale:.3f}">\n{body}\n    </group>')

save("ic_launcher_foreground", 108, 108, group(0.088, 54, mark("#E0B86A", "#F8F9F5", "#216A61", "#F8F9F5")))
# One color: the front page is cut out by drawing it last in the background's place would need masks,
# so the small and monochrome marks keep the outline of both pages and the arrow.
save("ic_launcher_mono", 108, 108, group(0.088, 54, mark("#FFFFFFFF", "#FFFFFFFF", None, "#FFFFFFFF")))
save("ic_cocoon", 24, 24, group(0.036, 12, mark("#FFFFFFFF", "#FFFFFFFF", None, "#FFFFFFFF")))
with open(os.path.join(OUT, "ic_launcher_background.xml"), "w") as f:
    f.write("""<?xml version="1.0" encoding="utf-8"?>
<shape xmlns:android="http://schemas.android.com/apk/res/android">
    <gradient android:angle="270" android:startColor="@color/icon_top" android:endColor="@color/icon_bottom" />
</shape>
""")
print(len(os.listdir(OUT)), "drawables")
