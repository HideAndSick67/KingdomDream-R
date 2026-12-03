"""Юнит-тесты копирования файлов люка КД @ bb84097c."""
import hashlib
import tempfile
import unittest
from pathlib import Path

from vicho_hatch_assets import stage


class HatchAssets(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.source = self.root / "source"
        self.source.mkdir()
        self.output = self.root / "output"
        self.relative = "Audio/original.ogg"
        original = self.source / self.relative
        original.parent.mkdir()
        original.write_bytes(b"OggS\x01\x00\r\n")
        self.hashes = {self.relative: hashlib.sha256(original.read_bytes()).hexdigest()}

    def test_copies_exact_bytes(self):
        stage(self.source, self.output, self.hashes)
        self.assertEqual(
            (self.source / self.relative).read_bytes(),
            (self.output / self.relative).read_bytes(),
        )

    def test_detects_different_original_before_copying_any_files(self):
        invalid = dict(self.hashes, **{self.relative: "0" * 64})
        with self.assertRaises(ValueError):
            stage(self.source, self.output, invalid)
        self.assertFalse(self.output.exists())

    def test_missing_asset_is_not_recreated(self):
        invalid = dict(self.hashes, **{"Audio/absent.ogg": "0" * 64})
        with self.assertRaises(FileNotFoundError):
            stage(self.source, self.output, invalid)
        self.assertFalse(self.output.exists())
