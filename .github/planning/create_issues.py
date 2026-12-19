"""Crée les issues du planning à partir de issues.json (idempotent par titre)."""
import json
import subprocess
from pathlib import Path

REPO = "torkitt/torkitt"
HERE = Path(__file__).parent


def gh(*args, payload=None):
    result = subprocess.run(
        ["gh", "api", *args], input=json.dumps(payload) if payload else None,
        capture_output=True, text=True, check=True,
    )
    return json.loads(result.stdout) if result.stdout.strip() else None


existing = set()
page = 1
while True:
    batch = gh(f"repos/{REPO}/issues?state=all&per_page=100&page={page}")
    if not batch:
        break
    existing.update(item["title"] for item in batch)
    page += 1

gh("-X", "PATCH", f"repos/{REPO}/issues/8", "--input", "-",
   payload=json.loads((HERE / "fix-8.json").read_text(encoding="utf-8")))

for issue in json.loads((HERE / "issues.json").read_text(encoding="utf-8")):
    if issue["title"] in existing:
        print("déjà présente :", issue["title"])
        continue
    issue["assignees"] = ["ivan-14-dev"]
    created = gh(f"repos/{REPO}/issues", "--input", "-", payload=issue)
    print(f"#{created['number']} {created['title']}")
