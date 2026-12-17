"""Code2Quest turns your coding work into a game."""

from importlib.metadata import PackageNotFoundError, version

try:
    __version__ = version("code2quest")
except PackageNotFoundError:  # running from a source checkout that is not installed
    __version__ = "0.0.0"
