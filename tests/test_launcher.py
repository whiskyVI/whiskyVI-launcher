"""Offline tests. All paths, measurements and device identifiers used here are fixtures."""
import contextlib
import json
import re
import shutil
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch
import zipfile

from tools import comparar, licences, package, preview

ROOT = package.ROOT


class SourceTests(unittest.TestCase):
    def test_lockfile_and_manifest(self):
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
        roots = [item for item in lock["package"] if "source" not in item]
        self.assertEqual(len(roots), 1)
        self.assertEqual(roots[0]["name"], manifest["package"]["name"])
        self.assertEqual(roots[0]["version"], manifest["package"]["version"])
        self.assertFalse(manifest["package"]["publish"])
        self.assertEqual(manifest["package"]["license"], "GPL-3.0-or-later")
        self.assertTrue(all("checksum" in x for x in lock["package"] if "source" in x))

    def test_launcher_has_no_default_game(self):
        text = (ROOT / "src/launch.rs").read_text(encoding="utf-8")
        self.assertNotIn("DEFAULT_GAME", text)
        self.assertNotIn("/home/", text)
        self.assertIn("game: String::new()", text)
        self.assertIn("program: String::new()", text)
        self.assertNotIn("C:\\Users\\", text)

    def test_source_archive(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name) / "test.zip"
            package.source_zip(output)
            with zipfile.ZipFile(output) as z:
                self.assertIsNone(z.testzip())
                self.assertEqual(set(z.namelist()), {"whiskyVI/" + x for x in package.FILES})
                self.assertIn("whiskyVI/.github/workflows/build.yml", z.namelist())
                for entry in z.namelist():
                    self.assertNotIn("/motor/", entry)
                    self.assertNotIn(Path(entry).suffix.lower(),
                                     (".exe", ".dll", ".rpf", ".csv", ".zip", ".gz", ".log"))
            with self.assertRaises(FileExistsError):
                package.source_zip(output)

    def test_workflow_requires_an_explicit_run(self):
        workflow = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("contents: read", workflow)
        for command in ("push:", "pull_request:", "contents: write", "gh release", "git push"):
            self.assertNotIn(command, workflow)

    def test_third_party_notices(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "LICENSES").mkdir()
            (root / "LICENSES" / "LICENSE.txt").write_text("test")
            (root / "NOTICE").write_text("test")
            meta = {"source": "registry", "id": "example", "name": "example",
                    "version": "1.0", "manifest_path": str(root / "Cargo.toml")}
            out = root / "notices-out"
            package.notices(out, {"resolve": {"nodes": [{"id": "example"}]}, "packages": [meta]})
            self.assertTrue((out / "example-1.0" / "LICENSES" / "LICENSE.txt").is_file())
            self.assertTrue((out / "example-1.0" / "NOTICE").is_file())


    def test_language_coverage(self):
        rows = (ROOT / "src/strings.txt").read_text(encoding="utf-8").splitlines()
        self.assertEqual(rows[0].split("|")[1:], list(preview.LANGUAGES))
        ids = set()
        for row in rows[1:]:
            key, *translations = row.split("|")
            self.assertEqual(len(translations), 6)
            self.assertTrue(all(t.strip() for t in translations))
            self.assertNotIn(key, ids)
            ids.add(key)
        code = "\n".join((ROOT / f).read_text(encoding="utf-8") for f in
                         ("ui.slint", "src/main.rs", "src/launch.rs"))
        self.assertEqual(ids, set(re.findall(r'\b(?:translate|t)\("(\w+)"\)', code)))

    def test_upstream_supplements_are_pinned_and_copied(self):
        reviewed = licences.reviewed()
        self.assertEqual(len(reviewed), 14)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            packages = []
            for crate, entry in reviewed.items():
                name, version = re.split(r"-(?=\d+\.\d+\.\d+)", crate, maxsplit=1)
                folder = root / crate
                folder.mkdir()
                packages.append({"name": name, "version": version, "license": entry["license"],
                                 "manifest_path": str(folder / "Cargo.toml"),
                                 "id": crate, "source": "registry"})
            dest = root / "out"
            licences.notices(dest, {"resolve": {"nodes": packages}, "packages": packages})
            items = json.loads((dest / "dependencies.json").read_text(encoding="utf-8"))
            self.assertEqual({item["crate"] for item in items}, set(reviewed))
            for item in items:
                self.assertTrue(item["files"] and item["checksum"])
                for f in item["files"]:
                    self.assertEqual((dest / item["crate"] / f).read_bytes(),
                                     (ROOT / "licences" / f).read_bytes())

    def test_missing_or_changed_notices_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "supplements"
            shutil.copytree(ROOT / "licences", folder)
            (folder / "taffy.txt").write_text("changed")
            with self.assertRaises(ValueError):
                licences.reviewed(folder)
            pkg = {"source": "registry", "id": "new", "name": "new",
                   "version": "1.0.0", "manifest_path": str(root / "Cargo.toml")}
            with self.assertRaises(ValueError):
                licences.notices(root / "out", {"resolve": {"nodes": [pkg]}, "packages": [pkg]})


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.a = self.root / "a"
        self.b = self.root / "b"
        self.a.mkdir()
        self.b.mkdir()
        self.session(self.a, "linux")
        self.session(self.b, "linux")

    def session(self, folder, flag, *, times=(0, 2, 4, 6), memory=100, driver="test"):
        text = "tempo_s,vram_total_usada_mib,capacidade_mib,driver,plataforma,dispositivo\n"
        text += "".join(f"{x},{memory + i},256,{driver},{flag},10de:0001\n" for i, x in enumerate(times))
        (folder / "vram.csv").write_text(text, encoding="utf-8")
        (folder / "perfil.toml").write_text("[display]\n", encoding="utf-8")

    def compare(self, *arguments):
        output = io.StringIO()
        with patch.object(sys, "argv", ["comparar.py", str(self.a), str(self.b), *arguments]):
            with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
                comparar.principal()
        return output.getvalue()

    def test_equal_sessions(self):
        self.assertIn("+0.0 MiB", self.compare())

    def test_signed_difference_and_interval(self):
        self.session(self.b, "linux", memory=90)
        self.assertIn("-10.0 MiB", self.compare("--inicio", "2", "--fim", "6"))

    def test_short_sample_or_reversed_interval(self):
        for limits in (("--inicio", "4"), ("--inicio", "9", "--fim", "1")):
            with self.assertRaises(SystemExit):
                self.compare(*limits)

    def test_non_finite_or_unordered_samples(self):
        for values in ((0, 2, 1), ("nan", 1, 3), (0, 0, 1)):
            self.session(self.b, "linux", times=values)
            with self.assertRaises(SystemExit):
                self.compare()

    def test_invalid_memory(self):
        for memory in (-1, 9999):
            self.session(self.b, "linux", memory=memory)
            with self.assertRaises(SystemExit):
                self.compare()

    def test_mismatched_platforms(self):
        for flag in ("windows", "n/a"):
            self.session(self.b, flag)
            with self.assertRaises(SystemExit):
                self.compare()

    def test_windows_sessions(self):
        self.session(self.a, "windows")
        self.session(self.b, "windows")
        self.assertIn("+0.0 MiB", self.compare())

    def test_different_driver(self):
        self.session(self.b, "linux", driver="different")
        with self.assertRaises(SystemExit):
            self.compare()

    def test_settings_warning(self):
        (self.b / "perfil.toml").write_text("[display]\nhud = false\n", encoding="utf-8")
        self.assertIn("perfis são diferentes", self.compare())

    def test_cli_rejects_missing_data(self):
        result = subprocess.run([sys.executable, str(ROOT / "tools/comparar.py"),
                                 str(self.a), str(self.root / "missing")],
                                capture_output=True, check=False)
        self.assertEqual(result.returncode, 2)


class PreviewTests(unittest.TestCase):
    def test_missing_screens_fail(self):
        with tempfile.TemporaryDirectory() as temp:
            with self.assertRaises(FileNotFoundError):
                preview.validate(Path(temp))

    def test_non_png_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder / "inicio.png").write_bytes(b"not an image")
            with self.assertRaises(ValueError):
                preview.validate(folder)


if __name__ == "__main__":
    unittest.main()
