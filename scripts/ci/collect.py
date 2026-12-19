"""Record an untrusted run's GitHub artifact identity without opening its archive."""
import json
import os
from pathlib import Path
import re
import urllib.request


def receipt(event, listing, repository):
    run = event["workflow_run"]
    sha = run["head_sha"]
    if not (
        event["action"] == "completed"
        and run["event"] == "pull_request"
        and run["status"] == "completed"
        and run["conclusion"] == "success"
        and run["path"] == ".github/workflows/check.yml"
        and run["repository"]["full_name"] == repository
        and re.fullmatch("[0-9a-f]{64}", sha)
        and run["run_attempt"] == 1
        and listing["total_count"] == 1
    ):
        raise ValueError("untrusted run identity or incomplete listing")
    artifact, = listing["artifacts"]
    origin = artifact["workflow_run"]
    if not (
        origin["id"] == run["id"]
        and origin["head_sha"] == sha
        and origin["repository_id"] == run["repository"]["id"]
        and artifact["name"] == "workspace-checks-" + sha
        and artifact["expired"] is False
        and 0 < artifact["size_in_bytes"] <= 8 * 1024 * 1024
        and re.fullmatch("sha256:[0-9a-f]{64}", artifact["digest"])
    ):
        raise ValueError("artifact identity mismatch")
    return {"repository": repository, "run": run["id"], "revision": sha,
            "artifact": artifact["id"], "digest": artifact["digest"],
            "classification": "untrusted-diagnostic"}


if __name__ == "__main__":
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
    repo = os.environ["GITHUB_REPOSITORY"]
    run_id = int(event["workflow_run"]["id"])
    url = f"https://api.github.com/repos/{repo}/actions/runs/{run_id}/artifacts"
    request = urllib.request.Request(url, headers={
        "Authorization": "Bearer " + os.environ["GH_TOKEN"],
        "Accept": "application/vnd.github+json",
    })
    with urllib.request.urlopen(request, timeout=15) as response:
        listing = json.load(response)
    print(json.dumps(receipt(event, listing, repo), sort_keys=True))
