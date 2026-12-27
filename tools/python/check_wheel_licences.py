"""Checks that each wheel in a folder holds the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

For each .whl file in FOLDER, the wheel must hold one file per licence name under
*.dist-info/licenses/, and its bytes must equal the root file once line ends are made the same
(CRLF becomes LF). Exits with status 1 and a message on the first difference.
"""

import sys
import zipfile
from pathlib import Path

LICENCE_NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normal_ends(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel_path: Path) -> None:
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in LICENCE_NAMES:
            matches = [
                entry
                for entry in names
                if entry.rsplit("/", 1)[-1] == name
                and "/licenses/" in entry
                and ".dist-info/" in entry
            ]
            if len(matches) != 1:
                raise SystemExit(
                    f"check_wheel_licences: ERROR: {wheel_path.name} needs one "
                    f"*.dist-info/licenses/{name}, found {matches}"
                )
            wheel_bytes = normal_ends(wheel.read(matches[0]))
            root_bytes = normal_ends((ROOT / name).read_bytes())
            if wheel_bytes != root_bytes:
                raise SystemExit(
                    f"check_wheel_licences: ERROR: {wheel_path.name}: {name} differs "
                    "from the repository root"
                )


def main(argv: list) -> int:
    if len(argv) != 2:
        raise SystemExit("usage: check_wheel_licences.py FOLDER")
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise SystemExit(f"check_wheel_licences: ERROR: no .whl file in {folder}")
    for wheel_path in wheels:
        check_wheel(wheel_path)
    print(f"check_wheel_licences: {len(wheels)} wheel(s) hold the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
