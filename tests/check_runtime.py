"""Check file validation and localized previews without launching a selected program."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from tools.preview import validate, SCREENS


def smoke(binary: Path):
    windows = os.name == "nt"
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        prefs, game, runtime = [base / p for p in ("whiskyVI", "Local test & accents á", "runtime")]
        for folder in (prefs, game, runtime):
            folder.mkdir()
        env = {**os.environ, "XDG_CONFIG_HOME": str(base), "APPDATA": str(base)}
        config = prefs / "launcher.toml"
        config.write_text("engine = 0\n", encoding="utf-8")

        def run(candidate, expected):
            result = subprocess.run([binary, "--verificar", candidate], env=env, cwd=base,
                                    capture_output=True, timeout=25)
            if result.returncode != expected:
                raise RuntimeError(f"expected {expected}, received {result.returncode} "
                                   + result.stderr.decode("utf-8", errors="replace")[:240])
            return result

        run(game, 1)
        if windows:
            target = runtime / "vodka.exe"
            config.write_text("vodka = " + json.dumps(str(target)) + "\n", encoding="utf-8")
            (game / "game_scarlett_master.exe").touch()
            run(game, 1)
            (game / "shaders.rpf").touch()
            run(game, 1)
            target.touch()
            run(game, 1)
            (runtime / "D3D12").mkdir()
            (runtime / "D3D12" / "D3D12Core.dll").touch()
            run(game, 0)
        else:
            target = game / "App & Test"
            target.write_bytes(b"MZ")
            target.chmod(0o700)
            run(target, 1)
            run(binary, 1)
            shutil.copyfile("/bin/false", target)
            target.chmod(0o600)
            run(target, 1)
            target.chmod(0o700)
            for language, phrase in [("pt_PT.UTF-8", "Ficheiro Linux"), ("en_GB.UTF-8", "Linux file")]:
                env.update(LANGUAGE=language, LANG=language, LC_ALL=language, LC_MESSAGES=language)
                assert phrase in run(target, 0).stdout.decode(), language
        if not list((prefs / "sessoes").glob("*/verificacao.json")):
            raise RuntimeError("Diagnostic was not recorded")
        print("Offline file checks passed. No game was started.")
        samples = {}
        for tag, lang in (("en-GB", "en"), ("pt_BR", "pt"), ("fr-CH", "fr"), ("de-CH", "de"),
                          ("es-MX", "es"), ("it-CH", "it"), ("zz-ZZ", "en")):
            dest = base / tag
            subprocess.run([binary, "--preview", dest, tag], env=env, check=True, cwd=base, timeout=90)
            validate(dest, lang)
            frames = tuple((dest / (name + ".png")).read_bytes() for name in SCREENS)
            if lang in samples:
                assert frames == samples[lang], "English fallback"
            samples[lang] = frames
        for i in range(len(SCREENS)):
            assert len({view[i] for view in samples.values()}) == 6, SCREENS[i]
        print("All four screens rendered in six languages. English fallback verified.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    smoke(parser.parse_args().binary.resolve())
