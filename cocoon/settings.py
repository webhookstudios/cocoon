"""Remembers the last format and options per kind of file, and where results go."""
import json
import os

from . import formats


def config_dir():
    base = os.environ.get('XDG_CONFIG_HOME') or os.path.expanduser('~/.config')
    return os.path.join(base, 'cocoon')


class Settings:
    def __init__(self):
        self.path = os.path.join(config_dir(), 'settings.json')
        try:
            with open(self.path) as f:
                self.data = json.load(f)
        except (OSError, ValueError):
            self.data = {}
        self.data.setdefault('outdir', '')          # '' means next to the originals
        self.data.setdefault('targets', {})         # kind -> target key
        self.data.setdefault('options', formats.defaults())
        for k, v in formats.defaults().items():
            self.data['options'].setdefault(k, v)
        self.data.setdefault('width', 760)
        self.data.setdefault('height', 620)

    def __getitem__(self, key):
        return self.data[key]

    def set(self, key, value):
        self.data[key] = value
        self.save()

    def save(self):
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        tmp = self.path + '.tmp'
        with open(tmp, 'w') as f:
            json.dump(self.data, f, indent=1)
        os.replace(tmp, self.path)
