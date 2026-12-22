"""Emit the file-contract index. A catalog link is not a test result."""
import csv
import hashlib
import json
from pathlib import Path
import re
import sys


def load(path):
    return json.loads(Path(path).read_bytes())


def unique(mapping, key, value):
    if key in mapping:
        raise ValueError(f"duplicate identifier {key}")
    mapping[key] = value


def index():
    manifest = load("contracts/requirements/file-contracts.json")
    requirements = {}
    tests = {}
    for group in [manifest, *map(load, manifest["additional_manifests"])]:
        for row in group["requirements"]:
            unique(requirements, row["id"], row["contract"])
            path = Path(row["contract"])
            raw = path.read_bytes()
            lines = raw.decode().splitlines()
            for name in row["specified_tests"]:
                pattern = re.compile(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])")
                line = next((i for i, text in enumerate(lines, 1) if pattern.search(text)), None)
                if not line:
                    raise ValueError(f"{name} missing from {path}")
                unique(tests, name, (row["id"], path, line, hashlib.sha256(raw).hexdigest()))
    return tests


def references(tests):
    roots = set(re.findall(r"ZR-\d+", Path("REQUIREMENTS.md").read_text()))
    links = {name: set() for name in tests}
    cases = {}
    for path in sorted(Path("contracts/acceptance").glob("*/*.json")):
        if path.name.endswith(".schema.json"):
            continue
        data = load(path)
        for field in ("cases", "configuration_cases", "deadline_cases"):
            for case in data.get(field, []):
                key = case["id"]
                unique(cases, key, path)
                ids = case.get("requirements", data.get("specified_tests", []))
                if "requirement" in case:
                    ids = [case["requirement"]]
                if path.parent.name == "foundation":
                    ids = [key]
                if not ids or not ({"expected", "expect"} & case.keys()):
                    raise ValueError(f"incomplete case {key}")
                for name in ids:
                    if name in tests:
                        links[name].add(key)
                    elif name not in roots:
                        raise ValueError(f"{path} {key} references unknown {name}")
    if not cases or not tests:
        raise ValueError("empty catalog or requirements")
    print(f"{len(cases)} cases, {sum(map(bool, links.values()))}/{len(tests)} IDs linked",
          file=sys.stderr)
    return links


if __name__ == "__main__":
    tests = index()
    links = references(tests)
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["test_id", "requirement", "contract", "line", "sha256", "catalog_cases"])
    for name, row in sorted(tests.items()):
        output.writerow([name, *row, " ".join(sorted(links[name]))])
