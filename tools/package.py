"""Package only the launcher. No credentials, downloads, pushes or publication."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

if __package__:
    from .preview import validate
    from .licences import compiled_sources, notices, reviewed
else:
    from preview import validate
    from licences import compiled_sources, notices, reviewed

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
FILES = (
    ".gitattributes", ".gitignore", ".github/workflows/build.yml",
    "Cargo.lock", "Cargo.toml", "LICENSE", "README.md", "NOTICE.md", "CHANGELOG.md",
    "build.rs", "ui.slint", "src/launch.rs", "src/main.rs",
    "docs/GUIA.pt.md", "tools/comparar.py", "tools/package.py", "tools/preview.py",
    "tests/test_launcher.py", "tests/check_runtime.py", "src/i18n.rs", "src/strings.txt",
    "tools/licences.py", "docs/RELEASE.fr.md", "licences/upstream.json",
    *sorted({"licences/" + t["file"] for p in reviewed().values() for t in p["texts"]}),
)


def source_zip(output: Path):
    """An allowlist also keeps existing local engines and old archives out of the repository."""
    with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_DEFLATED) as archive:
        for name in FILES:
            src = ROOT / name
            if src.resolve() != src or not src.is_file():
                raise ValueError(f"Ficheiro de origem inválido · {name}")
            info = zipfile.ZipInfo(f"whiskyVI/{name}", (2026, 12, 22, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, src.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)


def build_bundle(platform: str, output: Path, source: Path, crates: Path):
    windows = platform == "Windows"
    if windows != (os.name == "nt") or (not windows and not sys.platform.startswith("linux")):
        raise ValueError("Compile e empacote no sistema de destino.")
    suffix = ".exe" if windows else ""
    binary = ROOT / "target" / "release" / ("whiskyvi-launcher" + suffix)
    header = b"MZ" if windows else b"\x7fELF"
    with binary.open("rb") as stream:
        if stream.read(len(header)) != header:
            raise ValueError("Formato inesperado do launcher.")
    subprocess.run([sys.executable, ROOT / "tests/check_runtime.py", binary], check=True)
    host = "x86_64-pc-windows-msvc" if windows else "x86_64-unknown-linux-gnu"
    args = ["cargo", "+stable", "metadata", "--format-version", "1", "--locked",
            "--filter-platform", host]
    metadata = json.loads(subprocess.check_output(args, cwd=ROOT))
    compiled = compiled_sources(metadata, crates)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "whiskyVI"
        folder.mkdir()
        preview = folder / "preview"
        subprocess.run([binary, "--preview", preview], check=True, cwd=folder, timeout=90)
        validate(preview)
        notices(folder / "licences", metadata, compiled)
        assets = [(binary, "whiskyVI" + suffix), (source, source.name)]
        assets.extend((ROOT / f, f) for f in ("LICENSE", "NOTICE.md", "README.md",
                                              "docs/GUIA.pt.md", "docs/RELEASE.fr.md",
                                              "tools/comparar.py"))
        for src, rel in assets:
            dest = folder / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(src.read_bytes())
        if not windows:
            (folder / "whiskyVI").chmod(0o755)
        if windows:
            with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_DEFLATED) as pack:
                for path in sorted(folder.rglob("*")):
                    if path.is_file():
                        pack.write(path, path.relative_to(folder.parent))
        else:
            with tarfile.open(output, "x:gz") as pack:
                pack.add(folder, arcname="whiskyVI")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=["source", "Linux", "Windows"])
    args = parser.parse_args()
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    source = dist / f"whiskyVI-{VERSION}-GitHub.zip"
    paths = [source]
    source_zip(source)
    if args.target != "source":
        ext = ".zip" if args.target == "Windows" else ".tar.gz"
        package = dist / f"whiskyVI-{VERSION}-{args.target}-x64{ext}"
        crates = dist / f"whiskyVI-{VERSION}-{args.target}-sources.zip"
        build_bundle(args.target, package, source, crates)
        paths.extend([package, crates])
    with (dist / "SHA256SUMS").open("x", encoding="ascii", newline="\n") as out:
        for path in paths:
            with path.open("rb") as stream:
                digest = hashlib.file_digest(stream, "sha256").hexdigest()
            print(f"{digest}  {path.name}", file=out)
            print(path.name)


if __name__ == "__main__":
    main()
