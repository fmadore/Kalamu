"""The model watch: the catalogue's models and prices against the providers' and public lists.

Run by .github/workflows/model-watch.yml (docs/development.md, *The model watch*), in three
steps that never share a job:

    # With the keys (KALAMU_<PROVIDER>_API_KEY) and nothing else: the providers' free list calls.
    python3 scripts/model-watch/watch.py fetch-lists --out lists

    # Without a key: OpenRouter's and LiteLLM's public price lists, and the providers' release
    # notes (notes.py, api.json).
    python3 scripts/model-watch/watch.py fetch-prices --out prices
    python3 scripts/model-watch/watch.py fetch-notes --out notes

    # Without a key or the network: the comparison and the report.
    python3 scripts/model-watch/watch.py report --lists lists --prices prices --notes notes \
        --out report

Python 3 standard library only. A key goes into a request's headers, never its address, and
never into anything printed or written: errors are reduced to a status or a reason, with every
key the program holds taken out. The program never changes the catalogue, and the release
notes' requests carry no key.

Tests: python3 -m unittest discover -s scripts/model-watch
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

import analysis
import notes

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent

KEY_VARIABLES = {
    "gemini": "KALAMU_GEMINI_API_KEY",
    "openai": "KALAMU_OPENAI_API_KEY",
    "anthropic": "KALAMU_ANTHROPIC_API_KEY",
    "mistral": "KALAMU_MISTRAL_API_KEY",
}

GEMINI_MODELS = "https://generativelanguage.googleapis.com/v1beta/models"
OPENAI_MODELS = "https://api.openai.com/v1/models"
ANTHROPIC_MODELS = "https://api.anthropic.com/v1/models"
MISTRAL_MODELS = "https://api.mistral.ai/v1/models"
# The version the app sends (API_VERSION in crates/providers/src/anthropic.rs); a test holds
# the two together.
ANTHROPIC_VERSION = "2026-10-21"

OPENROUTER_MODELS = "https://openrouter.ai/api/v1/models"
LITELLM_PRICES = (
    "https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json"
)

USER_AGENT = "kalamu-model-watch"
TIMEOUT = 60
MAX_BYTES = 32 * 1024 * 1024
MAX_PAGES = 20


class FetchError(Exception):
    """A request that failed, said without its address's query, its headers or its body."""


def redact(text: str, secrets: list[str]) -> str:
    for secret in secrets:
        if secret:
            text = text.replace(secret, "[key]")
    # Anything shaped like a key, in case one came back inside an error.
    text = re.sub(r"AIza[0-9A-Za-z_\-]{20,}", "[key]", text)
    text = re.sub(r"\bsk-[0-9A-Za-z_\-]{10,}", "[key]", text)
    return text


def http_get_bytes(url: str, headers: dict[str, str]) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, **headers})
    try:
        with urllib.request.urlopen(request, timeout=TIMEOUT) as answer:
            body = answer.read(MAX_BYTES + 1)
    except urllib.error.HTTPError as error:
        raise FetchError(f"HTTP {error.code}") from None
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        reason = getattr(error, "reason", error)
        raise FetchError(f"network: {type(reason).__name__}") from None
    if len(body) > MAX_BYTES:
        raise FetchError("answer larger than 32 MB")
    return body


def http_get_json(url: str, headers: dict[str, str]) -> dict:
    body = http_get_bytes(url, headers)
    try:
        return json.loads(body)
    except ValueError:
        raise FetchError("answer is not JSON") from None


def with_retry(get_json, url: str, headers: dict[str, str]) -> dict:
    """One more try after a network failure or a 5xx or 429, a few seconds later."""
    try:
        return get_json(url, headers)
    except FetchError as error:
        if not re.match(r"network|HTTP (5\d\d|429)", str(error)):
            raise
        time.sleep(5)
        return get_json(url, headers)


def list_pages(provider: str, key: str, get_json) -> list[dict]:
    """Every page of a provider's model list, the key in the headers alone."""
    pages: list[dict] = []
    if provider == "gemini":
        token = None
        for _ in range(MAX_PAGES):
            query = {"pageSize": "1000"}
            if token:
                query["pageToken"] = token
            page = with_retry(
                get_json,
                GEMINI_MODELS + "?" + urllib.parse.urlencode(query),
                {"x-goog-api-key": key},
            )
            pages.append(page)
            token = page.get("nextPageToken")
            if not token:
                break
    elif provider == "anthropic":
        after = None
        for _ in range(MAX_PAGES):
            query = {"limit": "1000"}
            if after:
                query["after_id"] = after
            page = with_retry(
                get_json,
                ANTHROPIC_MODELS + "?" + urllib.parse.urlencode(query),
                {"x-api-key": key, "anthropic-version": ANTHROPIC_VERSION},
            )
            pages.append(page)
            after = page.get("last_id")
            if not page.get("has_more") or not after:
                break
    elif provider == "openai":
        pages.append(with_retry(get_json, OPENAI_MODELS, {"Authorization": f"Bearer {key}"}))
    elif provider == "mistral":
        pages.append(with_retry(get_json, MISTRAL_MODELS, {"Authorization": f"Bearer {key}"}))
    else:
        raise ValueError(provider)
    return pages


def fetch_list(provider: str, key: str, get_json=http_get_json) -> dict:
    """A provider's list as `report` reads it: a status and the normalised models."""
    if not key.strip():
        return {"provider": provider, "status": "no-key"}
    try:
        pages = list_pages(provider, key.strip(), get_json)
    except FetchError as error:
        return {"provider": provider, "status": "error", "error": redact(str(error), [key])}
    models = analysis.NORMALISE[provider](pages)
    return {"provider": provider, "status": "ok", "models": models}


def write_json(path: Path, data) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def read_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def cmd_fetch_lists(args) -> int:
    out = Path(args.out)
    keys = [os.environ.get(v, "") for v in KEY_VARIABLES.values()]
    for provider, variable in KEY_VARIABLES.items():
        result = fetch_list(provider, os.environ.get(variable, ""))
        write_json(out / f"{provider}.json", result)
        said = (
            f"{len(result['models'])} models"
            if result["status"] == "ok"
            else result.get("error", result["status"])
        )
        print(redact(f"{provider}: {said}", keys))
    return 0


def cmd_fetch_prices(args) -> int:
    out = Path(args.out)
    for name, url in (("openrouter", OPENROUTER_MODELS), ("litellm", LITELLM_PRICES)):
        try:
            write_json(out / f"{name}.json", with_retry(http_get_json, url, {}))
            print(f"{name}: read")
        except FetchError as error:
            print(f"{name}: {error}")
    return 0


def http_get_text(url: str, headers: dict[str, str]) -> str:
    try:
        return http_get_bytes(url, headers).decode("utf-8")
    except UnicodeDecodeError:
        raise FetchError("answer is not UTF-8 text") from None


def fetch_notes(config: dict, get_text=http_get_text) -> dict:
    """A provider's release notes page, as `report` reads it, with no key."""
    try:
        text = with_retry(get_text, config["url"], {"Accept": "text/markdown, text/html"})
    except FetchError as error:
        return {"status": "error", "error": str(error)}
    return {"status": "ok", "text": text}


def cmd_fetch_notes(args) -> int:
    out = Path(args.out)
    api = read_json(Path(args.api)) or {}
    for provider, config in api.get("providers", {}).items():
        result = fetch_notes(config)
        write_json(out / f"{provider}.json", result)
        said = f"{len(result['text'])} characters" if result["status"] == "ok" else result["error"]
        print(f"{provider} notes: {said}")
    return 0


def cmd_report(args) -> int:
    catalog = read_json(Path(args.catalog))
    if catalog is None:
        print(f"cannot read {args.catalog}", file=sys.stderr)
        return 1
    known = read_json(Path(args.known)) or {}
    mapping = read_json(Path(args.mapping)) or {}
    today = dt.date.fromisoformat(args.today) if args.today else dt.datetime.now(dt.UTC).date()

    lists = {}
    if args.lists:
        for provider in analysis.CLOUD:
            listing = read_json(Path(args.lists) / f"{provider}.json")
            if listing is not None:
                lists[provider] = listing
    sources = {}
    for name in ("openrouter", "litellm"):
        sources[name] = read_json(Path(args.prices) / f"{name}.json") if args.prices else None

    findings = analysis.check_notes(catalog, today)
    list_findings, additions = analysis.check_lists(catalog, lists, known, today)
    findings += list_findings
    findings += analysis.check_prices(catalog, sources, mapping, known, today)
    if args.notes:
        api = read_json(Path(args.api)) or {}
        pages = {}
        for provider in analysis.CLOUD:
            page = read_json(Path(args.notes) / f"{provider}.json")
            if page is not None:
                pages[provider] = page
        findings += notes.check_notes_pages(pages, api, catalog, today)

    previous = None
    if args.previous:
        found = read_json(Path(args.previous))
        if isinstance(found, dict) and found.get("number"):
            previous = found
    decision = analysis.decide(findings, previous)

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    summary = analysis.render(findings, additions, catalog, today, mapping, args.run_url)
    (out / "summary.md").write_text(summary, encoding="utf-8")
    (out / "issue.md").write_text(
        analysis.render(findings, additions, catalog, today, mapping, args.run_url, True),
        encoding="utf-8",
    )
    (out / "comment.md").write_text(
        analysis.render_comment(decision, findings, args.run_url), encoding="utf-8"
    )
    write_json(out / "known-additions.json", additions)
    counts = {
        level: sum(1 for f in findings if f.level == level and f.kind != "price-table")
        for level in analysis.LEVELS
    }
    write_json(
        out / "result.json",
        {
            "action": decision["action"],
            "issue": previous["number"] if previous else None,
            "fingerprint": analysis.digest(analysis.fingerprint(findings)),
            "counts": counts,
        },
    )
    if args.summary:
        with open(args.summary, "a", encoding="utf-8") as handle:
            handle.write(summary + "\n")
    print(f"{counts['due']} due, {counts['warn']} to look at, action: {decision['action']}")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)

    lists = commands.add_parser("fetch-lists", help="the providers' model lists (needs keys)")
    lists.add_argument("--out", required=True)
    lists.set_defaults(run=cmd_fetch_lists)

    prices = commands.add_parser("fetch-prices", help="OpenRouter's and LiteLLM's price lists")
    prices.add_argument("--out", required=True)
    prices.set_defaults(run=cmd_fetch_prices)

    release = commands.add_parser("fetch-notes", help="the providers' release notes (no key)")
    release.add_argument("--api", default=str(HERE / "api.json"))
    release.add_argument("--out", required=True)
    release.set_defaults(run=cmd_fetch_notes)

    report = commands.add_parser("report", help="compare, and write the report (no network)")
    report.add_argument("--catalog", default=str(ROOT / "crates" / "catalog" / "catalog.json"))
    report.add_argument("--known", default=str(HERE / "known.json"))
    report.add_argument("--mapping", default=str(HERE / "mapping.json"))
    report.add_argument("--lists", help="the folder fetch-lists wrote")
    report.add_argument("--prices", help="the folder fetch-prices wrote")
    report.add_argument("--notes", help="the folder fetch-notes wrote")
    report.add_argument("--api", default=str(HERE / "api.json"))
    report.add_argument("--previous", help="the open issue as JSON: number, body")
    report.add_argument("--today", help="YYYY-MM-DD, default today in UTC")
    report.add_argument("--run-url", default="")
    report.add_argument("--summary", help="a file the summary is appended to")
    report.add_argument("--out", required=True)
    report.set_defaults(run=cmd_report)

    args = parser.parse_args(argv)
    return args.run(args)


if __name__ == "__main__":
    sys.exit(main())
