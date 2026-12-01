#!/usr/bin/env python3
"""Pack Tabler's published SVGs and categories without altering their geometry.

Pass @tabler/icons 3.52.0's npm tarball as the sole argument. Run from any
working directory; the generator lives alongside its output and MIT license.
"""

from hashlib import sha512
import json
from pathlib import Path
import re
import sys
import tarfile

DIGEST = (
    "76574a94935f3bf8199c62dc218d17d84145288306c0bfeb12f4ea825bc18003c58"
    "b08fda5938237957749fd06ca3aba7e85f855098b74e9ac4b8c3915d58a03"
)


def main(archive: Path) -> None:
    if sha512(archive.read_bytes()).hexdigest() != DIGEST:
        raise SystemExit("Expected the official @tabler/icons 3.52.0 archive")

    directory = Path(__file__).resolve().parent
    rows = {}
    with tarfile.open(archive) as package:
        def read(name: str) -> str:
            file = package.extractfile(f"package/{name}")
            if file is None:
                raise ValueError(f"Missing release file: {name}")
            with file:
                return file.read().decode("utf-8")

        if read("LICENSE") != (directory / "LICENSE").read_text(encoding="utf-8"):
            raise ValueError("Check the bundled MIT license against upstream")

        for name, icon in json.loads(read("icons.json")).items():
            category = icon["category"]
            for variant in icon["styles"]:
                if variant not in ("outline", "filled"):
                    raise ValueError(f"Unexpected icon variant: {variant}")
                key = f"{name}-filled" if variant == "filled" else name
                svg = re.sub(r"\s+", " ", read(f"icons/{variant}/{name}.svg")).strip()
                if key in rows or re.search(r"[\r\n\t]", key + category):
                    raise ValueError(f"Invalid catalog record: {key}")
                rows[key] = f"{category}\t{svg}"

    with (directory / "icons.tsv").open("w", encoding="utf-8", newline="\n") as output:
        for name, record in sorted(rows.items()):
            output.write(f"{name}\t{record}\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
