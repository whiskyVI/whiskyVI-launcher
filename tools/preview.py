"""Check the rendered UI and anonymous profile exports without opening any game."""
import argparse
from pathlib import Path
import struct
import tomllib

LANGUAGES = ("en", "pt", "fr", "de", "es", "it")
PRESETS = (("1280x720", 30), ("1280x720", 60), ("1664x936", 60))
SCALERS = {"linux": ("linear", "fsr", "nis"), "windows": ("default", "dlss", "fsr", "xess")}
SCREENS = ("inicio", "opcoes", "win", "win-opcoes")


def check(ok, description):
    if not ok:
        raise ValueError(description)


def validate(folder: Path, language=None):
    for stem in SCREENS:
        filename = folder / f"{stem}.png"
        with filename.open("rb") as stream:
            header = stream.read(24)
        check(header.startswith(b"\x89PNG\r\n\x1a\n") and header[12:16] == b"IHDR",
              f"{filename.name} · formato PNG inválido")
        check(struct.unpack(">II", header[16:24]) == (902, 686), f"{stem} · tamanho inesperado")
    actual = (folder / "language.txt").read_text(encoding="ascii")
    check(actual in LANGUAGES and (not language or actual == language), f"Idioma incorreto · {actual}")
    for platform, options in SCALERS.items():
        linux = platform == "linux"
        keys = {"format", "platform", "resolution", "fps"}
        keys.update(("gamescope", "filter", "screen") if linux else ("upscaler", "quality"))

        def read(name):
            data = tomllib.loads((folder / name).read_text(encoding="utf-8"))
            check(set(data) == keys, f"{name} · campos inesperados")
            check(data["format"] == "whiskyVI/1" and data["platform"] == platform, name)
            if linux:
                check(data["gamescope"] and data["screen"] == "1920x1080", name)
            return data

        for i, (size, fps) in enumerate(PRESETS):
            name = f"{platform}-{i}.toml"
            profile = read(name)
            check((profile["resolution"], profile["fps"]) == (size, fps), name)
        for i, mode in enumerate(options):
            name = f"{platform}-scale-{i}.toml"
            check(read(name)["filter" if linux else "upscaler"] == mode, name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    validate(args.directory)
    print("4 ecrãs, 3 perfis por plataforma e 7 opções de escala verificados.")
