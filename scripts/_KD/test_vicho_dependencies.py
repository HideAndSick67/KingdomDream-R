"""Юнит-тесты описи Vicho; основание формата — оригинал КД @ bb84097c."""
import tempfile
import unittest
from pathlib import Path

import vicho_dependencies as inventory


class Inventory(unittest.TestCase):
    def test_signed_floors_from_prototype_not_filename(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            config = root / "Prototypes/_KD/Maps/Vicho.yml"
            config.parent.mkdir(parents=True)
            config.write_text("""
- type: gameMap
  id: Vicho
  mapPath: /Maps/Base.yml
  stations:
    Vicho:
      components:
      - type: CEStationZLevels
        mapsBelow: [/Maps/Deep.yml, /Maps/Closest.yml]
        mapsAbove: [/Maps/Top.yml]
""")
            self.assertEqual(inventory.pair(root), {0: "/Maps/Base.yml", -1: "/Maps/Closest.yml"})

    def test_tile_alias_parent_and_visual_dependency(self):
        indexed = {
            ("tileAlias", "Old"): [("Prototypes/_CE/alias.yml", {"target": "New"})],
            ("tile", "New"): [("Prototypes/_KD/new.yml",
                               {"parent": "Base", "sprite": "/Textures/_KD/new.png"})],
            ("tile", "Base"): [("Prototypes/_CE/base.yml", {"baseTurf": "Space"})],
        }
        selected, absent, ambiguous, assets = inventory.closure({("tile", "Old")}, indexed)
        self.assertEqual(set(selected), {("tileAlias", "Old"), ("tile", "New"), ("tile", "Base")})
        self.assertEqual(absent, ["tile:Space"])
        self.assertEqual(ambiguous, {})
        self.assertEqual(assets, ["Textures/_KD/new.png"])

    def test_duplicates_are_reported_not_resolved_silently(self):
        selected, absent, duplicates, _ = inventory.closure(
            {("entity", "CEWall")}, {("entity", "CEWall"): [("a", {}), ("b", {})]}
        )
        self.assertEqual(selected, {})
        self.assertEqual(absent, [])
        self.assertEqual(duplicates, {"entity:CEWall": ["a", "b"]})

    def test_entity_refs_components_and_tiles_are_separate(self):
        refs, components = inventory.map_requirements({
            "tilemap": {0: "Space", 1: "KDTransparent"},
            "entities": [{"proto": "Wall", "entities": [
                {"components": [{"type": "Transform"}, {"type": "CEZPhysics"}]},
                {"components": [{"type": "Transform"}]},
            ]}]
        })
        self.assertEqual(refs, {("tile", "Space"), ("tile", "KDTransparent"), ("entity", "Wall")})
        self.assertEqual(components, {"CEZPhysics": 1, "Transform": 2})

    def test_stage_preserves_referenced_definition_and_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            source, out = Path(tmp) / "src", Path(tmp) / "out"
            relative = "Prototypes/_CE/tile.yml"
            reference = source / relative
            reference.parent.mkdir(parents=True)
            reference.write_text("- type: tile\n  id: Keep\n  sprite: /Textures/keep.png\n- type: tile\n  id: Skip\n")
            image = source / "Textures/keep.png"
            image.parent.mkdir()
            image.write_bytes(b"sample bytes")
            manifest = {"prototypes": {"tile:Keep": relative}, "absent_in_source": [], "ambiguous_in_source": {}}
            result = inventory.stage_tiles(source, out, manifest)
            self.assertEqual([p["id"] for p in inventory.read(out / relative)], ["Keep"])
            self.assertEqual((out / "Textures/keep.png").read_bytes(), image.read_bytes())
            self.assertEqual(result["assets"], 1)
            with self.assertRaises(FileExistsError):
                inventory.stage_tiles(source, out, manifest)

    def test_resource_paths_stay_in_root(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                inventory.pack_path(Path(tmp), "/Maps/../../outside.yml")


if __name__ == "__main__":
    unittest.main()
