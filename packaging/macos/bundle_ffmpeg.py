#!/usr/bin/env python3
"""Puts FFmpeg (ffmpeg and ffprobe) and every library they need into the app, for both
kinds of Mac.

    bundle_ffmpeg.py Cocoon.app arm64=PREFIX x86_64=PREFIX

Each PREFIX is a conda-forge environment holding ffmpeg for that processor. The programs go
to Contents/MacOS beside cocoon, the libraries to Contents/Frameworks; they are pointed at
each other and joined into universal files, so the app runs on any Mac with nothing else
installed. (Adapted from Fireside's macos_bundle.py.)
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

app = pathlib.Path(sys.argv[1])
prefixes = {arch: pathlib.Path(path).resolve() for arch, path in (a.split('=', 1) for a in sys.argv[2:])}
macos = app / 'Contents' / 'MacOS'
frameworks = app / 'Contents' / 'Frameworks'
licenses = app / 'Contents' / 'Resources' / 'licenses'
PROGRAMS = ('ffmpeg', 'ffprobe')


def run(*args):
    subprocess.run([str(a) for a in args], check=True)


def output(*args):
    return subprocess.check_output([str(a) for a in args], text=True)


def needs(binary):
    lines = output('otool', '-L', binary).splitlines()[1:]
    return [line.strip().split(' (compatibility')[0] for line in lines if line.strip()]


def rpaths(binary):
    return re.findall(r'cmd LC_RPATH\n\s+cmdsize \d+\n\s+path (.+?) \(offset', output('otool', '-l', binary))


def find(reference, origin, prefix):
    """The file a library reference means, seen from where the referring file came from."""
    if reference.startswith('/'):
        return pathlib.Path(reference)
    rest = reference.split('/', 1)[1]
    places = []
    if reference.startswith(('@loader_path/', '@executable_path/')):
        places.append(origin.parent)
    for path in rpaths(origin):
        places.append(pathlib.Path(path.replace('@loader_path', str(origin.parent)).replace('@executable_path', str(origin.parent))))
    places += [origin.parent, prefix / 'lib']
    for place in places:
        if (place / rest).exists():
            return place / rest
    sys.exit(f'cannot find {reference}, needed by {origin}')


def gather(prefix, into):
    """Copies the programs and all they need from `prefix` into into/bin and into/lib."""
    (into / 'bin').mkdir(parents=True)
    (into / 'lib').mkdir(parents=True)
    origins = {}
    waiting = []
    for name in PROGRAMS:
        src = prefix / 'bin' / name
        if not src.exists():
            sys.exit(f'there is no {name} in {prefix}')
        shutil.copy(src.resolve(), into / 'bin' / name)
        origins[('bin', name)] = src.resolve()
        waiting.append(('bin', name))
    while waiting:
        where, name = waiting.pop()
        copy, origin = into / where / name, origins[(where, name)]
        os.chmod(copy, 0o755)
        for reference in needs(copy):
            if reference.startswith(('/usr/lib/', '/System/')):
                continue
            wanted = pathlib.Path(reference).name
            if where == 'lib' and wanted == name:
                continue
            if ('lib', wanted) not in origins:
                source = find(reference, origin, prefix).resolve()
                if not source.is_relative_to(prefix):
                    sys.exit(f'{name} wants {source}, which is outside {prefix}')
                origins[('lib', wanted)] = source
                shutil.copy(source, into / 'lib' / wanted)
                waiting.append(('lib', wanted))
            # Programs sit in MacOS, libraries in Frameworks beside it.
            new = f'@loader_path/../Frameworks/{wanted}' if where == 'bin' else f'@loader_path/{wanted}'
            run('install_name_tool', '-change', reference, new, copy)
        if where == 'lib':
            run('install_name_tool', '-id', f'@loader_path/{name}', copy)
        for path in rpaths(copy):
            subprocess.run(['install_name_tool', '-delete_rpath', path, str(copy)], check=False)
    return origins


def packages_of(prefix, origins):
    """The conda packages the copied files belong to."""
    wanted = {str(path.relative_to(prefix)) for path in origins.values()}
    found = {}
    for record in (prefix / 'conda-meta').glob('*.json'):
        info = json.loads(record.read_text())
        if wanted & set(info.get('files', [])):
            found[info['name']] = info
    return found


frameworks.mkdir(parents=True, exist_ok=True)
licenses.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory() as work:
    gathered = {}
    listing = ['FFmpeg (Contents/MacOS/ffmpeg and ffprobe) and the libraries in Contents/Frameworks',
               'come from conda-forge. Their source code and build recipes are at',
               'https://github.com/conda-forge, one "-feedstock" per package.', '']
    for arch, prefix in prefixes.items():
        staging = pathlib.Path(work) / arch
        origins = gather(prefix, staging)
        gathered[arch] = staging
        listing.append(f'For {arch}:')
        for name, info in sorted(packages_of(prefix, origins).items()):
            listing.append(f'  {name} {info["version"]} {info.get("build", "")} ({info.get("license", "see its license file")})')
            texts = pathlib.Path(info.get('extracted_package_dir', '')) / 'info' / 'licenses'
            if texts.is_dir():
                shutil.copytree(texts, licenses / name, dirs_exist_ok=True)
        listing.append('')
    (licenses / 'bundled-ffmpeg.txt').write_text('\n'.join(listing))

    both = 0
    for where, dest in (('bin', macos), ('lib', frameworks)):
        names = sorted({f.name for staging in gathered.values() for f in (staging / where).iterdir()})
        for name in names:
            slices = [staging / where / name for staging in gathered.values() if (staging / where / name).exists()]
            if len(slices) > 1:
                run('lipo', '-create', *slices, '-output', dest / name)
                both += 1
            else:
                shutil.copy(slices[0], dest / name)

for library in frameworks.glob('*.dylib'):
    run('codesign', '--force', '--sign', '-', library)
for name in PROGRAMS:
    run('codesign', '--force', '--sign', '-', macos / name)
print(f'Bundled FFmpeg with {len(list(frameworks.glob("*.dylib")))} libraries, {both} files for both kinds of Mac')
