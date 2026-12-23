from __future__ import annotations

import hashlib
import io
import json
import shutil
import sys
import tempfile
import tomllib
import unittest
import zipfile
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import package


class PackageTests(unittest.TestCase):
    def check_archive(self, system: str, host: str, suffix: str) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in (
                "Cargo.toml", "Cargo.lock", "LICENSE", "inventory-cli/README.md",
                "inventory-cli/fixtures/inventory.csv", "sum-service/README.md",
            ):
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(package.ROOT / name, target)
            version = tomllib.loads((root / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]
            release = root / "target" / host / "release"
            release.mkdir(parents=True)
            binaries = {}
            for app in ("inventory-cli", "sum-server", "sum-client"):
                binary = release / (app + suffix)
                binary.write_bytes(app.encode())
                binaries["bin/" + binary.name] = hashlib.sha256(binary.read_bytes()).hexdigest()

            metadata = json.dumps({"packages": [], "resolve": {"nodes": []}})
            with (
                patch.object(package, "ROOT", root),
                patch.object(sys, "argv", ["package.py", "--version", version]),
                patch.object(package.platform, "system", return_value=system),
                patch.object(package.platform, "machine", return_value="x86_64"),
                patch.object(package.platform, "platform", return_value=system),
                patch.object(package.subprocess, "check_output", side_effect=[f"host: {host}", metadata]),
                patch.object(package.subprocess, "run"),
                redirect_stdout(io.StringIO()),
                redirect_stderr(io.StringIO()) as errors,
            ):
                package.main()
                with self.assertRaises(SystemExit) as repeated:
                    package.main()
                self.assertEqual(repeated.exception.code, 2)
                self.assertIn("Refusing to overwrite", errors.getvalue())

            archive_path, = (root / "target/packages").glob("*.zip")
            digest = hashlib.sha256(archive_path.read_bytes()).hexdigest()
            self.assertEqual(archive_path.with_suffix(".zip.sha256").read_text().strip(),
                             f"{digest}  {archive_path.name}")
            with zipfile.ZipFile(archive_path) as archive:
                self.assertEqual(len(archive.namelist()), len(set(archive.namelist())))
                self.assertEqual(json.loads(archive.read("BUILD-INFO.json"))["binaries_sha256"], binaries)
                extracted = root / "extracted"
                archive.extractall(extracted)
            self.assertTrue((extracted / "inventory-cli/fixtures/inventory.csv").is_file())
            self.assertTrue((extracted / "inventory-cli/README.md").is_file())
            for name, expected in binaries.items():
                self.assertEqual(hashlib.sha256((extracted / name).read_bytes()).hexdigest(), expected)

    def test_linux_executable_and_example_directory(self) -> None:
        self.check_archive("Linux", "x86_64-unknown-linux-gnu", "")

    def test_windows_executable_and_example_directory(self) -> None:
        self.check_archive("Windows", "x86_64-pc-windows-msvc", ".exe")


if __name__ == "__main__":
    unittest.main()
