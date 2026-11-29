#!/usr/bin/python3
"""Makes one small sample file of every kind Cocoon converts.

    python3 tests/make_samples.py FOLDER

Writes Holiday Clip.mkv (6 s, picture and sound), Morning Song.mp3, Logo.png (transparent),
Sunset.avif, Leaf Drawing.svg, Notes.docx, Slides.odp (3 slides), Budget.xlsx and Report.pdf (3 pages).
"""
import os
import subprocess
import sys
import tempfile

import gi

gi.require_version('Gst', '1.0')
from gi.repository import Gst  # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402

out = os.path.abspath(sys.argv[1])
os.makedirs(out, exist_ok=True)
Gst.init(None)


def gst(desc):
    pipe = Gst.parse_launch(desc)
    pipe.set_state(Gst.State.PLAYING)
    msg = pipe.get_bus().timed_pop_filtered(60 * Gst.SECOND, Gst.MessageType.EOS | Gst.MessageType.ERROR)
    pipe.set_state(Gst.State.NULL)
    if msg is None or msg.type == Gst.MessageType.ERROR:
        raise SystemExit(f'sample failed: {desc}\n{msg.parse_error() if msg else "timeout"}')


def soffice(src, fmt):
    profile = os.path.join(tempfile.gettempdir(), 'cocoon-sample-profile')
    subprocess.run(['soffice', f'-env:UserInstallation=file://{profile}', '--headless', '--convert-to', fmt,
                    '--outdir', out, src], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


clip = os.path.join(out, 'Holiday Clip.mkv')
gst(f'videotestsrc num-buffers=180 pattern=smpte ! video/x-raw,width=640,height=360,framerate=30/1 ! '
    f'x264enc speed-preset=ultrafast ! h264parse ! matroskamux name=m ! filesink location="{clip}" '
    f'audiotestsrc num-buffers=282 wave=sine freq=440 ! audioconvert ! vorbisenc ! m.')
song = os.path.join(out, 'Morning Song.mp3')
gst(f'audiotestsrc num-buffers=430 wave=sine freq=330 ! audioconvert ! lamemp3enc ! id3v2mux ! '
    f'filesink location="{song}"')

logo = Image.new('RGBA', (600, 400), (0, 0, 0, 0))
d = ImageDraw.Draw(logo)
d.ellipse((150, 50, 450, 350), fill=(31, 107, 95, 255))
d.rectangle((260, 140, 340, 260), fill=(240, 200, 90, 255))
logo.save(os.path.join(out, 'Logo.png'))

sunset = Image.new('RGB', (800, 500))
for y in range(500):
    ImageDraw.Draw(sunset).line([(0, y), (800, y)], fill=(250, 120 + y // 5, 60 + y // 4))
tmp_png = os.path.join(tempfile.gettempdir(), 'cocoon-sunset.png')
sunset.save(tmp_png)
gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf  # noqa: E402
GdkPixbuf.Pixbuf.new_from_file(tmp_png).savev(os.path.join(out, 'Sunset.avif'), 'avif', [], [])

with open(os.path.join(out, 'Leaf Drawing.svg'), 'w') as f:
    f.write('<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200" viewBox="0 0 24 24">'
            '<path d="M5 19c0-8 6-14 14-14 0 8-6 14-14 14z M5 19l9-9" fill="#9fd4a8" stroke="#1f6b5f" '
            'stroke-width="1.5" stroke-linecap="round"/></svg>')

with tempfile.TemporaryDirectory() as t:
    html = os.path.join(t, 'Notes.html')
    with open(html, 'w') as f:
        f.write('<html><body><h1>Trip notes</h1><p>Pack the tent, the stove and two maps.</p>'
                '<ul><li>Water</li><li>Snacks</li></ul></body></html>')
    soffice(html, 'docx:MS Word 2007 XML')

    csv = os.path.join(t, 'Budget.csv')
    with open(csv, 'w') as f:
        f.write('Item,Cost\nTent,120\nStove,45\nMaps,12\nTotal,=SUM(B2:B4)\n')
    soffice(csv, 'xlsx:Calc MS Excel 2007 XML')

    slides = ''.join(
        f'<draw:page draw:name="Slide {n}"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="3cm">'
        f'<draw:text-box><text:p>Slide {n}: {title}</text:p></draw:text-box></draw:frame></draw:page>'
        for n, title in ((1, 'Where we go'), (2, 'What we bring'), (3, 'When we leave')))
    fodp = os.path.join(t, 'Slides.fodp')
    with open(fodp, 'w') as f:
        f.write('<?xml version="1.0" encoding="UTF-8"?><office:document '
                'xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" '
                'xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" '
                'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
                'xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" '
                'office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">'
                f'<office:body><office:presentation>{slides}</office:presentation></office:body></office:document>')
    soffice(fodp, 'odp')

    rep = os.path.join(t, 'Report.html')
    with open(rep, 'w') as f:
        f.write('<html><body>' + ''.join(
            f'<h1 style="page-break-before:always">Part {n}</h1><p>The camp report, part {n}.</p>'
            for n in (1, 2, 3)) + '</body></html>')
    soffice(rep, 'pdf:writer_web_pdf_Export')

print('\n'.join(sorted(os.listdir(out))))
