#!/usr/bin/env python3
"""Valide les exemples et les cas de conformité contre les schémas TORKITT.

Usage : python3 tools/scripts/validate_schemas.py
Dépendances : pip install jsonschema pyyaml
"""

import json
import sys
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]

SCHEMAS = {
    ("torkitt.dev/v1", "Application"): "schemas/uag/application.v1.schema.json",
    ("torkitt.dev/v1", "Graph"): "schemas/uag/graph.v1.schema.json",
    ("torkitt.dev/v1", "Contract"): "schemas/uac/contract.v1.schema.json",
}


def load_validators():
    validators = {}
    for key, rel in SCHEMAS.items():
        schema = json.loads((ROOT / rel).read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(schema)
        validators[key] = Draft202012Validator(schema)
    return validators


def errors_for(path, validators):
    doc = yaml.safe_load(path.read_text(encoding="utf-8"))
    if not isinstance(doc, dict):
        return ["le document n'est pas un objet"]
    key = (doc.get("apiVersion"), doc.get("kind"))
    if key not in validators:
        return [f"apiVersion/kind inconnus : {key}"]
    return [
        f"{'/'.join(map(str, e.absolute_path)) or '<racine>'}: {e.message}"
        for e in validators[key].iter_errors(doc)
    ]


def main():
    validators = load_validators()
    failures = 0
    checked = 0

    must_pass = sorted(ROOT.glob("schemas/*/examples/*.yaml"))
    must_pass += sorted(ROOT.glob("conformance/*/valid/*.yaml"))
    must_pass += sorted(ROOT.glob("examples/*/torkitt.yaml"))
    must_fail = sorted(ROOT.glob("conformance/*/invalid/*.yaml"))

    for path in must_pass:
        checked += 1
        errs = errors_for(path, validators)
        if errs:
            failures += 1
            print(f"[-] {path.relative_to(ROOT)} devrait être valide :")
            for e in errs:
                print(f"      {e}")
        else:
            print(f"[+] {path.relative_to(ROOT)}")

    for path in must_fail:
        checked += 1
        if errors_for(path, validators):
            print(f"[+] {path.relative_to(ROOT)} (rejeté comme attendu)")
        else:
            failures += 1
            print(f"[-] {path.relative_to(ROOT)} devrait être rejeté")

    print(f"\n[*] {checked} fichiers vérifiés, {failures} échec(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
