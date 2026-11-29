"""Video and audio, with GStreamer.

The file is looked at first (streams, size, length), then a pipeline is built for exactly what it
has: decoder -> scale/convert -> encoders -> muxer -> file. Animated GIFs pull frames out through an
appsink and are written by Pillow, since GStreamer has no GIF encoder.
"""
import os

import gi

gi.require_version('Gst', '1.0')
gi.require_version('GstPbutils', '1.0')
gi.require_version('GstVideo', '1.0')
from gi.repository import Gst, GstPbutils, GstVideo  # noqa: E402

from .common import Cancelled, Failed, check, place, temp_dir  # noqa: E402

Gst.init(None)

# What each output needs: container, video encoder choices, audio encoder choices.
PLANS = {
    'mp4': ('mp4mux', 'h264', 'aac'), 'mov': ('qtmux', 'h264', 'aac'),
    'mkv': ('matroskamux', 'h264', 'opus'), 'webm': ('webmmux', 'vp9', 'opus'),
    'mp3': (None, None, 'mp3'), 'm4a': ('mp4mux', None, 'aac'), 'ogg': ('oggmux', None, 'vorbis'),
    'opus': ('oggmux', None, 'opus'), 'flac': (None, None, 'flac'), 'wav': (None, None, 'wav'),
}
ENCODERS = {
    'h264': ('x264enc', 'openh264enc'), 'vp9': ('vp9enc', 'vp8enc'),
    'aac': ('avenc_aac', 'voaacenc', 'fdkaacenc'), 'opus': ('opusenc',), 'vorbis': ('vorbisenc',),
    'mp3': ('lamemp3enc',), 'flac': ('flacenc',), 'wav': ('wavenc',),
}
PACKAGES = {
    'x264enc': 'gstreamer1.0-plugins-ugly', 'openh264enc': 'gstreamer1.0-plugins-bad',
    'avenc_aac': 'gstreamer1.0-libav', 'voaacenc': 'gstreamer1.0-plugins-bad', 'lamemp3enc': 'gstreamer1.0-plugins-good',
    'vp9enc': 'gstreamer1.0-plugins-good', 'opusenc': 'gstreamer1.0-plugins-base',
}
AUDIO_KBPS = {'high': 256, 'balanced': 192, 'small': 112}
OPUS_KBPS = {'high': 192, 'balanced': 128, 'small': 80}
X264_Q = {'high': 19, 'balanced': 23, 'small': 28}
BITS_PER_PIXEL = {'high': 0.12, 'balanced': 0.07, 'small': 0.04}


def find(kind):
    for name in ENCODERS[kind]:
        if Gst.ElementFactory.find(name):
            return name
    need = PACKAGES.get(ENCODERS[kind][0], 'more GStreamer plugins')
    raise Failed(f'No {kind.upper()} encoder is installed. Install {need} to make this format.')


def make(factory, **props):
    el = Gst.ElementFactory.make(factory, None)
    if el is None:
        raise Failed(f'The GStreamer element "{factory}" is missing')
    for k, v in props.items():
        k = k.rstrip('_').replace('_', '-')
        if el.find_property(k) is None:
            continue
        if isinstance(v, str):
            Gst.util_set_object_arg(el, k, v)
        else:
            el.set_property(k, v)
    return el


class Info:
    def __init__(self, path):
        uri = Gst.filename_to_uri(os.path.abspath(path))
        try:
            info = GstPbutils.Discoverer.new(15 * Gst.SECOND).discover_uri(uri)
        except Exception as e:
            raise Failed(f"Couldn't read this file: {getattr(e, 'message', e)}")
        self.uri = uri
        self.duration = info.get_duration() / Gst.SECOND if info.get_duration() > 0 else 0
        v = [s for s in info.get_video_streams() if not s.is_image()]
        self.audio = bool(info.get_audio_streams())
        self.video = bool(v)
        if v:
            s = v[0]
            self.width, self.height = s.get_width(), s.get_height()
            self.par = (s.get_par_num() or 1) / (s.get_par_denom() or 1)
            fd = s.get_framerate_denom()
            self.fps = s.get_framerate_num() / fd if fd else 0
        else:
            self.width = self.height = 0
            self.par = 1
            self.fps = 0


def describe(path):
    """A short line about the file for the list: '1:05 · 1920×1080' or '3:12'."""
    try:
        i = Info(path)
    except Failed:
        return ''
    parts = []
    if i.duration:
        m, s = divmod(int(round(i.duration)), 60)
        h, m = divmod(m, 60)
        parts.append(f'{h}:{m:02d}:{s:02d}' if h else f'{m}:{s:02d}')
    if i.video:
        parts.append(f'{i.width}×{i.height}')
    return ' · '.join(parts)


def even(n):
    n = int(round(n))
    return max(2, n - n % 2)


def out_size(info, choice):
    w = info.width * info.par
    h = info.height
    if choice != 'original' and h > int(choice):
        w, h = w * int(choice) / h, int(choice)
    return even(w), even(h)


def convert(job, report):
    if job.target.key == 'gif':
        return to_gif(job, report)
    info = Info(job.src)
    mux_name, vkind, akind = PLANS[job.target.key]
    q = job.opts.get('quality', 'balanced')
    want_video = bool(vkind) and info.video
    want_audio = info.audio and not (vkind and job.opts.get('audio') == 'remove')
    if vkind and not info.video:
        raise Failed('This file has no picture to put in a video. Pick an audio format instead.')
    if not vkind and not info.audio:
        raise Failed('This file has no sound to save.')
    if not want_video and not want_audio:
        raise Failed('Nothing left to save once the sound is removed.')

    tmp = os.path.join(temp_dir(job), 'out.' + job.target.ext)
    pipe = Gst.Pipeline.new('convert')
    src = make('uridecodebin', uri=info.uri)
    sink = make('filesink', location=tmp)
    pipe.add(src)
    pipe.add(sink)
    mux = None
    if mux_name:
        mux = make(mux_name, faststart=True)
        pipe.add(mux)
        mux.link(sink)

    def chain(*els):
        for el in els:
            pipe.add(el)
        for a, b in zip(els, els[1:]):
            if not a.link(b):
                raise Failed(f"Couldn't connect {a.get_factory().get_name()} to {b.get_factory().get_name()}")
        return els[0]

    heads = {}
    if want_video:
        w, h = out_size(info, job.opts.get('video_size', 'original'))
        caps = Gst.Caps.from_string(f'video/x-raw,format=I420,width={w},height={h},pixel-aspect-ratio=1/1')
        enc_name = find(vkind)
        fps = info.fps if 1 < info.fps < 121 else 30
        bitrate = int(w * h * fps * BITS_PER_PIXEL[q])
        if enc_name == 'x264enc':
            enc = make(enc_name, pass_='qual', quantizer=X264_Q[q], speed_preset='faster')
        elif enc_name == 'openh264enc':
            enc = make(enc_name, bitrate=bitrate, complexity='medium')
        elif enc_name in ('vp9enc', 'vp8enc'):
            enc = make(enc_name, target_bitrate=bitrate, deadline=1, cpu_used=4, row_mt=True,
                       threads=max(2, min(16, os.cpu_count() or 2)), end_usage='vbr')
        else:
            enc = make(enc_name)
        parts = [make('queue'), make('videoconvert'), make('videoscale'), make('capsfilter', caps=caps), enc]
        if vkind == 'h264':
            parts.append(make('h264parse'))
        parts.append(make('queue'))
        heads['video'] = chain(*parts)
        parts[-1].link(mux)
    if want_audio:
        enc_name = find(akind)
        if akind == 'mp3':
            enc = make(enc_name, target='bitrate', bitrate=AUDIO_KBPS[q] + (64 if q == 'high' else 0), cbr=True)
        elif akind == 'aac':
            enc = make(enc_name, bitrate=AUDIO_KBPS[q] * 1000)
        elif akind == 'opus':
            enc = make(enc_name, bitrate=OPUS_KBPS[q] * 1000)
        elif akind == 'vorbis':
            enc = make(enc_name, quality={'high': 0.7, 'balanced': 0.5, 'small': 0.3}[q])
        else:
            enc = make(enc_name)
        parts = [make('queue'), make('audioconvert'), make('audioresample'), enc]
        if akind == 'aac' and Gst.ElementFactory.find('aacparse'):
            parts.append(make('aacparse'))
        if akind == 'mp3':
            if Gst.ElementFactory.find('xingmux'):
                parts.append(make('xingmux'))
            if Gst.ElementFactory.find('id3v2mux'):
                parts.append(make('id3v2mux'))
        parts.append(make('queue'))
        heads['audio'] = chain(*parts)
        if mux:
            parts[-1].link(mux)
        else:
            parts[-1].link(sink)

    def pad_added(_src, pad):
        caps = pad.get_current_caps() or pad.query_caps(None)
        name = caps.get_structure(0).get_name() if caps and caps.get_size() else ''
        kind = 'video' if name.startswith('video/') else 'audio' if name.startswith('audio/') else None
        head = heads.pop(kind, None) if kind else None
        if head is None:
            fake = make('fakesink', sync=False, async_=False)
            pipe.add(fake)
            fake.sync_state_with_parent()
            pad.link(fake.get_static_pad('sink'))
            return
        pad.link(head.get_static_pad('sink'))

    src.connect('pad-added', pad_added)
    run_pipeline(job, pipe, info.duration, report)
    place(job, tmp)


def run_pipeline(job, pipe, duration, report):
    bus = pipe.get_bus()
    if pipe.set_state(Gst.State.PLAYING) == Gst.StateChangeReturn.FAILURE:
        pipe.set_state(Gst.State.NULL)
        raise Failed("Couldn't start the conversion")
    try:
        while True:
            if job.cancelled:
                raise Cancelled()
            msg = bus.timed_pop_filtered(200 * Gst.MSECOND, Gst.MessageType.ERROR | Gst.MessageType.EOS)
            if msg is None:
                if duration:
                    ok, pos = pipe.query_position(Gst.Format.TIME)
                    if ok and pos > 0:
                        report(min(0.99, pos / Gst.SECOND / duration))
                continue
            if msg.type == Gst.MessageType.EOS:
                return
            err, _dbg = msg.parse_error()
            raise Failed(f'GStreamer: {err.message}')
    finally:
        pipe.set_state(Gst.State.NULL)


def to_gif(job, report):
    from PIL import Image
    info = Info(job.src)
    if not info.video:
        raise Failed('This file has no picture to make a GIF from.')
    width = min(int(job.opts.get('gif_size', '480')), even(info.width * info.par))
    height = even(width * info.height / (info.width * info.par))
    fps = int(job.opts.get('fps', '12'))
    if info.duration > 120:
        raise Failed('GIFs get huge past a minute or two. Trim the video first, or pick a video format.')
    pipe = Gst.parse_launch(
        f'uridecodebin name=src ! videoconvert ! videorate ! videoscale ! '
        f'video/x-raw,format=RGB,width={width},height={height},framerate={fps}/1,pixel-aspect-ratio=1/1 ! '
        f'appsink name=sink sync=false max-buffers=8 emit-signals=false')
    pipe.get_by_name('src').set_property('uri', info.uri)
    sink = pipe.get_by_name('sink')
    frames = []
    pipe.set_state(Gst.State.PLAYING)
    try:
        while True:
            check(job)
            sample = sink.emit('try-pull-sample', 200 * Gst.MSECOND)
            if sample is None:
                if sink.get_property('eos'):
                    break
                msg = pipe.get_bus().pop_filtered(Gst.MessageType.ERROR)
                if msg:
                    raise Failed(f'GStreamer: {msg.parse_error()[0].message}')
                continue
            vi = GstVideo.VideoInfo.new_from_caps(sample.get_caps())
            buf = sample.get_buffer()
            ok, m = buf.map(Gst.MapFlags.READ)
            if not ok:
                continue
            try:
                frames.append(Image.frombuffer('RGB', (vi.width, vi.height), bytes(m.data), 'raw', 'RGB',
                                               vi.stride[0], 1).copy())
            finally:
                buf.unmap(m)
            if info.duration:
                report(min(0.9, len(frames) / fps / info.duration * 0.9))
    finally:
        pipe.set_state(Gst.State.NULL)
    if not frames:
        raise Failed('No frames came out of this video.')
    check(job)
    # One shared palette keeps colors steady from frame to frame.
    palette = frames[len(frames) // 2].quantize(colors=255, method=Image.Quantize.MEDIANCUT)
    pal_frames = [f.quantize(palette=palette, dither=Image.Dither.FLOYDSTEINBERG) for f in frames]
    tmp = os.path.join(temp_dir(job), 'out.gif')
    pal_frames[0].save(tmp, save_all=True, append_images=pal_frames[1:], duration=int(1000 / fps), loop=0,
                       optimize=False, disposal=1)
    report(1.0)
    place(job, tmp)
