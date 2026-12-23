"""Build a verifiable notice inventory and archive the sources actually compiled."""
import hashlib
import json
from pathlib import Path
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = ROOT / "licences"


def lock_checksums():
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    return {f"{p['name']}-{p['version']}": p["checksum"] for p in packages if p.get("source")}


def reviewed(directory=UPSTREAM):
    entries = json.loads((directory / "upstream.json").read_text(encoding="utf-8"))
    checksums = lock_checksums()
    known = {}
    for entry in entries:
        name = entry["crate"]
        if (name in known or checksums.get(name) != entry["checksum"]
                or not entry["texts"] or not entry["license"]):
            raise ValueError(f"Check Cargo.lock and upstream notices for {name}")
        for text in entry["texts"]:
            path = directory / text["file"]
            if (path.parent != directory or path.is_symlink() or not path.is_file()
                    or not path.stat().st_size or hashlib.sha256(path.read_bytes()).hexdigest() != text["sha256"]):
                raise ValueError(f"Missing or altered licence for {name}")
        known[name] = entry
    return known


def licence_files(package):
    folder = Path(package["manifest_path"]).parent.resolve()
    names = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "AUTHORS")
    explicit = package.get("license_file")
    paths = set()
    if explicit:
        paths.add(folder / explicit)
    for item in folder.iterdir():
        if item.name.upper().startswith(names):
            if item.is_dir() and not item.is_symlink():
                paths.update(item.rglob("*"))
            else:
                paths.add(item)
    for path in sorted(paths):
        if (path.is_file() and path.suffix.lower() != ".json" and path.stat().st_size and not path.is_symlink()
                and path.resolve().is_relative_to(folder)):
            yield path, path.relative_to(folder)


def notices(destination: Path, metadata, compiled=None):
    destination.mkdir()
    known = reviewed()
    checksums = lock_checksums()
    entries = []
    missing = []
    active = {item["id"] for item in metadata["resolve"]["nodes"]}
    for pkg in metadata["packages"]:
        if not pkg["source"] or pkg["id"] not in active:
            continue
        name = f"{pkg['name']}-{pkg['version']}"
        if "/" in name or "\\" in name or ".." in name:
            raise ValueError("Unexpected crate name")
        entry = {"crate": name, "license": pkg.get("license"), "files": [],
                 "source": f"https://crates.io/crates/{pkg['name']}/{pkg['version']}",
                 "checksum": checksums.get(name),
                 "compiled": pkg["id"] in compiled if compiled is not None else None}
        for path, rel in licence_files(pkg):
            output = destination / name / rel
            output.parent.mkdir(parents=True, exist_ok=True)
            output.write_bytes(path.read_bytes())
            entry["files"].append(rel.as_posix())
        if name in known:
            item = known[name]
            if item["license"] != entry["license"]:
                raise ValueError(f"Changed licence expression for {name}")
            entry["upstream"] = item
            for text in item["texts"]:
                target = destination / name / text["file"]
                target.parent.mkdir(exist_ok=True)
                with target.open("xb") as out:
                    out.write((UPSTREAM / text["file"]).read_bytes())
                entry["files"].append(text["file"])
        if not entry["files"] or all(f.upper().startswith(("AUTHORS", "COPYRIGHT", "NOTICE")) for f in entry["files"]):
            missing.append(name)
        entries.append(entry)
    (destination / "dependencies.json").write_text(
        json.dumps(entries, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    (destination / "review.txt").write_text(
        f"Paquets examinés · {len(entries)}\nAvis à compléter · {len(missing)}\n" +
        "".join(f"{name}\n" for name in missing), encoding="utf-8", newline="\n")
    if missing:
        raise ValueError("Incomplete licence notices · " + ", ".join(missing))
    print(f"Notices complete for {len(entries)} packages, including {sum('upstream' in e for e in entries)} upstream supplements.")


def compiled_sources(metadata, output):
    # Cargo reports fresh and cached artifacts. Include build tools as well as linked libraries.
    args = ["cargo", "+stable", "build", "--release", "--locked", "--message-format=json-render-diagnostics"]
    records = subprocess.check_output(args, cwd=ROOT).decode("utf-8").splitlines()
    built = {item["package_id"] for item in map(json.loads, records)
             if item["reason"] == "compiler-artifact"}
    packages = {pkg["id"]: pkg for pkg in metadata["packages"]}
    if len(built) < 2 or built - packages.keys():
        raise ValueError("Missing metadata for a compiled package")
    checksums = lock_checksums()
    with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_STORED) as archive:
        for key in sorted(built):
            pkg = packages[key]
            if not pkg["source"]:
                if pkg["name"] != "whiskyvi-launcher":
                    raise ValueError("Unexpected local dependency")
                continue
            name = f"{pkg['name']}-{pkg['version']}"
            crate = Path(pkg["manifest_path"]).parent
            cache = crate.parents[2] / "cache" / crate.parent.name / (name + ".crate")
            data = cache.read_bytes()
            if hashlib.sha256(data).hexdigest() != checksums[name]:
                raise ValueError(f"Unexpected crate archive for {name}")
            archive.writestr("crates/" + name + ".crate", data)
        print(f"Archived and verified {len(archive.namelist())} Cargo sources.")
    return built
