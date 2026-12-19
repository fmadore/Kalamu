"""The model watch's reading and comparing, with no network and no clock.

Everything here takes data and returns data, so `test_analysis.py` runs it offline against the
recorded shapes in `fixtures/`. `watch.py` is the thin part that fetches and writes files.

What it compares (docs/decisions/2026-12-01-model-watch.md):

- the catalogue's own dated price notes ("until 2026-11-30", "from 1 January 2027") with today;
- the providers' own model lists with the catalogue: models no longer listed, models listed and
  not yet looked at, retirements the providers announce;
- the catalogue's prices with two public third-party lists (OpenRouter, LiteLLM), as a signal to
  confirm on the provider's own page, never as the truth.

A finding has a stable `key` (no count of days in it), so a report can say what changed since
the last one without repeating itself every day.
"""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import re
from dataclasses import dataclass, field

CLOUD = ("gemini", "openai", "anthropic", "mistral")

# Levels, most urgent first. `due` and `warn` open the issue; `info` is read in the job summary.
DUE, WARN, INFO = "due", "warn", "info"
LEVELS = (DUE, WARN, INFO)

# A dated note warns this many days before its date.
NOTE_LEAD_DAYS = 14
# A retirement a provider or a third-party list announces warns this many days before it.
RETIRE_LEAD_DAYS = 30

# Two prices differ when they are further apart than this share of the larger or this many
# dollars per million tokens, whichever is more.
PRICE_RELATIVE = 0.01
PRICE_ABSOLUTE = 0.005

# The catalogue's per-token price fields, with the words a report uses for each.
PRICE_FIELDS = {
    "input_per_mtok": "input",
    "output_per_mtok": "output",
    "cached_input_per_mtok": "cached input",
}

# Where each third-party list keeps each price, per token.
THIRD_PARTY_FIELDS = {
    "openrouter": {
        "input_per_mtok": "prompt",
        "output_per_mtok": "completion",
        "cached_input_per_mtok": "input_cache_read",
    },
    "litellm": {
        "input_per_mtok": "input_cost_per_token",
        "output_per_mtok": "output_cost_per_token",
        "cached_input_per_mtok": "cache_read_input_token_cost",
    },
}

SOURCE_NAMES = {"openrouter": "OpenRouter", "litellm": "LiteLLM"}
PROVIDER_NAMES = {
    "gemini": "Google Gemini",
    "openai": "OpenAI",
    "anthropic": "Anthropic",
    "mistral": "Mistral",
}

# How a catalogue id is looked up in each third-party list when mapping.json names nothing.
OPENROUTER_PREFIX = {
    "gemini": "google/",
    "openai": "openai/",
    "anthropic": "anthropic/",
    "mistral": "mistralai/",
}
LITELLM_PREFIX = {"gemini": "gemini/", "openai": "", "anthropic": "", "mistral": "mistral/"}
LITELLM_PROVIDER = {
    "gemini": "gemini",
    "openai": "openai",
    "anthropic": "anthropic",
    "mistral": "mistral",
}

# A listed id that is a catalogued id plus one of these is a dated snapshot of a model already
# known, never a new one: -20261001, -2026-10-01, -001, -1017.
SNAPSHOT_SUFFIX = re.compile(r"-(?:\d{8}|\d{4}-\d{2}-\d{2}|\d{3,4})$")


@dataclass
class Finding:
    level: str
    kind: str
    key: str
    title: str
    detail: str = ""
    provider: str = ""
    model: str = ""
    row: dict = field(default_factory=dict)


# ---------------------------------------------------------------------------------------------
# The catalogue


def cloud_models(catalog: dict) -> list[dict]:
    """The catalogue's models of a cloud provider, in its order."""
    return [m for m in catalog.get("models", []) if m.get("provider") in CLOUD]


def cloud_embeddings(catalog: dict) -> list[dict]:
    return [
        e
        for e in catalog.get("embedding_models", [])
        if e.get("provider") in CLOUD and not e.get("local")
    ]


def catalogued_ids(catalog: dict, provider: str) -> dict[str, dict]:
    """Every id the catalogue gives a provider's models, embedding models and decision models,
    to its entry."""
    ids = {m["id"]: m for m in cloud_models(catalog) if m["provider"] == provider}
    for e in cloud_embeddings(catalog) + catalog.get("decision_models", []):
        if e.get("provider") == provider:
            ids[e["id"]] = e
    return ids


def alias_ids(catalog: dict, provider: str) -> set[str]:
    return {a["id"] for a in catalog.get("aliases", []) if a.get("provider") == provider}


# ---------------------------------------------------------------------------------------------
# Dated notes

MONTHS = {
    name: number
    for number, name in enumerate(
        [
            "january",
            "february",
            "march",
            "april",
            "may",
            "june",
            "july",
            "august",
            "september",
            "october",
            "november",
            "december",
        ],
        start=1,
    )
}
_MONTH = "(" + "|".join(MONTHS) + ")"
_ISO = r"(\d{4})-(\d{2})-(\d{2})"
_DAY_MONTH = r"(\d{1,2})(?:st|nd|rd|th)? " + _MONTH + r",? (\d{4})"
_MONTH_DAY = _MONTH + r" (\d{1,2})(?:st|nd|rd|th)?,? (\d{4})"
# The word before a date says whether it is the last day of the old price ("until 2026-11-30":
# the change is the next day) or the first of the new one ("from 1 January 2027").
_UNTIL = re.compile(r"\b(until|till|through|to|before|ends?|ending)\s+(?:the\s+)?$", re.I)


def note_dates(note: str) -> list[tuple[dt.date, dt.date, str]]:
    """Each date a note names, as (the date written, the day the change takes effect, the text).

    Dates that cannot be real days are skipped rather than guessed.
    """
    found = []
    patterns = (
        (re.compile(_ISO), lambda g: (int(g[0]), int(g[1]), int(g[2]))),
        (re.compile(_DAY_MONTH, re.I), lambda g: (int(g[2]), MONTHS[g[1].lower()], int(g[0]))),
        (re.compile(_MONTH_DAY, re.I), lambda g: (int(g[2]), MONTHS[g[0].lower()], int(g[1]))),
    )
    for pattern, parts in patterns:
        for match in pattern.finditer(note):
            try:
                written = dt.date(*parts(match.groups()))
            except ValueError:
                continue
            before = note[: match.start()]
            effective = written + dt.timedelta(days=1) if _UNTIL.search(before) else written
            found.append((match.start(), written, effective, match.group(0)))
    found.sort()
    return [(written, effective, text) for _, written, effective, text in found]


def check_notes(catalog: dict, today: dt.date) -> list[Finding]:
    """A note whose date is near, or passed while the note is still there."""
    findings = []
    for model in cloud_models(catalog):
        note = (model.get("pricing") or {}).get("note") or ""
        for _written, effective, _text in note_dates(note):
            days = (effective - today).days
            row = {
                "model": model["id"],
                "note": note,
                "date": effective.isoformat(),
            }
            if days <= 0:
                findings.append(
                    Finding(
                        DUE,
                        "note",
                        f"note-due:{model['id']}:{effective.isoformat()}",
                        f"{model['id']}: the note's date has come ({effective.isoformat()})",
                        f"The catalogue still says: \u201c{note}\u201d. Update the price and "
                        "the note, or the note alone if the change was put off.",
                        model["provider"],
                        model["id"],
                        row | {"when": "passed" if days < 0 else "today"},
                    )
                )
            elif days <= NOTE_LEAD_DAYS:
                findings.append(
                    Finding(
                        WARN,
                        "note",
                        f"note-soon:{model['id']}:{effective.isoformat()}",
                        f"{model['id']}: the note's date is near ({effective.isoformat()})",
                        f"The catalogue says: \u201c{note}\u201d. Prepare the change for that day.",
                        model["provider"],
                        model["id"],
                        row | {"when": f"in {days} day{'s' if days != 1 else ''}"},
                    )
                )
    return findings


# ---------------------------------------------------------------------------------------------
# The providers' lists, normalised. Each provider's answer becomes a list of
# {"id", "name", "aliases", "deprecated", "retires", "replacement"}; nothing else is kept.


def _day(value) -> str | None:
    """A date or date-time as YYYY-MM-DD, or None."""
    if not value or not isinstance(value, str):
        return None
    match = re.match(r"(\d{4}-\d{2}-\d{2})", value)
    return match.group(1) if match else None


def normalise_gemini(pages: list[dict]) -> list[dict]:
    models = []
    for page in pages:
        for m in page.get("models", []) or []:
            name = m.get("name") or ""
            model_id = name.removeprefix("models/")
            if not model_id:
                continue
            models.append(
                {
                    "id": model_id,
                    "name": m.get("displayName") or "",
                    "aliases": [],
                    "deprecated": False,
                    "retires": None,
                    "replacement": None,
                }
            )
    return models


def normalise_openai(pages: list[dict]) -> list[dict]:
    models = []
    for page in pages:
        for m in page.get("data", []) or []:
            model_id = m.get("id") or ""
            # The account's own fine-tuned models are not the provider's releases, and their
            # ids name the organisation.
            if not model_id or model_id.startswith("ft:"):
                continue
            retires = _day(m.get("shutdown_date"))
            models.append(
                {
                    "id": model_id,
                    "name": "",
                    "aliases": [],
                    "deprecated": bool(retires),
                    "retires": retires,
                    "replacement": None,
                }
            )
    return models


def normalise_anthropic(pages: list[dict]) -> list[dict]:
    models = []
    for page in pages:
        for m in page.get("data", []) or []:
            model_id = m.get("id") or ""
            if not model_id:
                continue
            lifecycle = m.get("lifecycle") or "active"
            models.append(
                {
                    "id": model_id,
                    "name": m.get("display_name") or "",
                    "aliases": [],
                    "deprecated": lifecycle in ("deprecated", "retired"),
                    "retires": _day(m.get("retires_at")) if lifecycle != "active" else None,
                    "replacement": None,
                }
            )
    return models


def normalise_mistral(pages: list[dict]) -> list[dict]:
    models = []
    for page in pages:
        for m in page.get("data", []) or []:
            model_id = m.get("id") or ""
            if (
                not model_id
                or model_id.startswith("ft:")
                or (m.get("type") or "base") != "base"
                or m.get("internal")
            ):
                continue
            retires = _day(m.get("deprecation"))
            models.append(
                {
                    "id": model_id,
                    "name": m.get("name") or "",
                    "aliases": [a for a in (m.get("aliases") or []) if isinstance(a, str)],
                    "deprecated": bool(retires),
                    "retires": retires,
                    "replacement": m.get("deprecation_replacement_model") or None,
                }
            )
    return models


NORMALISE = {
    "gemini": normalise_gemini,
    "openai": normalise_openai,
    "anthropic": normalise_anthropic,
    "mistral": normalise_mistral,
}


# ---------------------------------------------------------------------------------------------
# The providers' lists against the catalogue


def _known_match(provider_known: dict, model_id: str) -> bool:
    if model_id in (provider_known.get("ids") or {}):
        return True
    for entry in provider_known.get("patterns") or []:
        if re.fullmatch(entry["pattern"], model_id):
            return True
    return False


def _snapshot_of(model_id: str, known: set[str]) -> bool:
    stem = SNAPSHOT_SUFFIX.sub("", model_id)
    return stem != model_id and stem in known


def check_lists(
    catalog: dict, lists: dict[str, dict], known: dict, today: dt.date
) -> tuple[list[Finding], dict[str, dict[str, str]]]:
    """Models gone from a provider's list, models new to it, retirements it announces.

    `lists` holds, per provider, what `watch.py fetch-lists` wrote: a status and the normalised
    models. Returns the findings and the ready-to-paste additions to known.json.
    """
    findings: list[Finding] = []
    additions: dict[str, dict[str, str]] = {}
    for provider in CLOUD:
        listing = lists.get(provider)
        if not listing or listing.get("status") != "ok":
            status = (listing or {}).get("status", "missing")
            error = (listing or {}).get("error", "")
            if status == "no-key":
                detail = "No key in the `live` environment for this provider."
                level = INFO
            elif status == "error":
                detail = f"The list could not be read: {error}."
                # A refused key needs the maintainer; a passing failure does not.
                level = WARN if re.search(r"\b40[13]\b", error) else INFO
            else:
                detail = "No list was fetched (the job with the keys did not run or failed)."
                level = INFO
            findings.append(
                Finding(
                    level,
                    "list-unread",
                    f"list-unread:{provider}:{status}:{error[:12]}",
                    f"{PROVIDER_NAMES[provider]}: model list not checked",
                    detail,
                    provider,
                )
            )
            continue

        listed = listing.get("models") or []
        by_name: dict[str, dict] = {}
        for entry in listed:
            for name in [entry["id"], *entry.get("aliases", [])]:
                by_name.setdefault(name, entry)

        catalogued = catalogued_ids(catalog, provider)
        old_ids = alias_ids(catalog, provider)
        provider_known = (known.get("providers") or {}).get(provider) or {}

        # Catalogued models: still listed, and what the provider says of their retirement.
        for model_id, entry in catalogued.items():
            if entry.get("retired"):
                continue
            seen = by_name.get(model_id)
            if seen is None:
                findings.append(
                    Finding(
                        DUE,
                        "gone",
                        f"gone:{provider}:{model_id}",
                        f"{model_id}: no longer in {PROVIDER_NAMES[provider]}'s list",
                        "Retired, renamed, or not open to this key. Check the provider's "
                        "deprecations page; a retired model gets `retired` in the catalogue "
                        "(never removed), a renamed one an alias.",
                        provider,
                        model_id,
                    )
                )
                continue
            findings += _retirement(
                provider, model_id, entry, seen, today, PROVIDER_NAMES[provider], known
            )

        # Listed models nobody has looked at yet.
        known_names = set(catalogued) | old_ids
        fresh = []
        for entry in listed:
            names = [entry["id"], *entry.get("aliases", [])]
            if any(n in known_names or _snapshot_of(n, known_names) for n in names):
                continue
            if any(_known_match(provider_known, n) for n in names):
                continue
            fresh.append(entry)
        if not fresh:
            continue
        additions[provider] = {
            e["id"]: f"seen {today.isoformat()}, not added: {e.get('name') or 'say why'}"
            for e in fresh
        }
        if not provider_known.get("seeded_on"):
            findings.append(
                Finding(
                    WARN,
                    "baseline",
                    f"baseline:{provider}",
                    f"{PROVIDER_NAMES[provider]}: the list of models already looked at is "
                    "not seeded",
                    (
                        f"{len(fresh)} ids are listed that"
                        if len(fresh) != 1
                        else "1 id is listed that"
                    )
                    + " the catalogue and known.json do not name. Read them in the "
                    "ready-to-paste block, add those to decline to "
                    f"`providers.{provider}.ids` in scripts/model-watch/known.json, and set "
                    "`seeded_on`; from then on only ids new since are reported.",
                    provider,
                    row={"count": len(fresh)},
                )
            )
            continue
        for e in fresh:
            aliases = [a for a in e.get("aliases", []) if a != e["id"]]
            findings.append(
                Finding(
                    WARN,
                    "new",
                    f"new:{provider}:{e['id']}",
                    f"{e['id']}: new in {PROVIDER_NAMES[provider]}'s list",
                    (e.get("name") or "") + (f" (also {', '.join(aliases)})" if aliases else ""),
                    provider,
                    e["id"],
                )
            )
    return findings, additions


def _retirement_acknowledged(known: dict | None, model: str, source: str, date: str) -> bool:
    source_key = source.lower()
    for ack in (known or {}).get("retirements") or []:
        if (
            ack.get("model") == model
            and str(ack.get("source") or "").lower() == source_key
            and ack.get("date") == date
        ):
            return True
    return False


def _retirement(
    provider: str,
    model_id: str,
    entry: dict,
    seen: dict,
    today: dt.date,
    source: str,
    known: dict | None = None,
) -> list[Finding]:
    """What a list says of a catalogued model's end, when the catalogue does not say it yet."""
    findings = []
    retires = seen.get("retires")
    replacement = seen.get("replacement")
    marked = entry.get("status") == "deprecated" or bool(entry.get("successor"))
    if seen.get("deprecated") and not marked:
        findings.append(
            Finding(
                WARN,
                "retiring",
                f"deprecated:{source}:{model_id}",
                f"{model_id}: {source} marks it deprecated",
                (f"It stops on {retires}. " if retires else "")
                + (f"{source} names {replacement} instead. " if replacement else "")
                + "The catalogue neither marks it deprecated nor gives it a successor.",
                provider,
                model_id,
            )
        )
    if (
        retires
        and not entry.get("retired")
        and not _retirement_acknowledged(known, model_id, source, retires)
    ):
        days = (dt.date.fromisoformat(retires) - today).days
        if days <= 0:
            findings.append(
                Finding(
                    DUE,
                    "retiring",
                    f"retired:{source}:{model_id}:{retires}",
                    f"{model_id}: {source} gives {retires} as its last day, now passed",
                    "Set `retired` in the catalogue once the provider no longer serves it.",
                    provider,
                    model_id,
                )
            )
        elif days <= RETIRE_LEAD_DAYS:
            findings.append(
                Finding(
                    WARN,
                    "retiring",
                    f"retires:{source}:{model_id}:{retires}",
                    f"{model_id}: {source} retires it on {retires}, in {days} days",
                    "Check that its successor is in place before then.",
                    provider,
                    model_id,
                )
            )
    return findings


# ---------------------------------------------------------------------------------------------
# Prices against the third-party lists


def openrouter_prices(answer: dict) -> dict[str, dict]:
    return {m["id"]: m for m in answer.get("data", []) or [] if isinstance(m, dict) and "id" in m}


def litellm_prices(answer: dict) -> dict[str, dict]:
    return {k: v for k, v in answer.items() if isinstance(v, dict) and k != "sample_spec"}


def _per_million(value) -> float | None:
    """A per-token price as dollars per million tokens; None when absent, zero or negative."""
    try:
        number = float(value)
    except (TypeError, ValueError):
        return None
    if number <= 0:
        return None
    return round(number * 1_000_000, 6)


def third_party_id(source: str, entry: dict, mapping: dict) -> tuple[str | None, bool]:
    """The id to look up in a source, and whether mapping.json named it.

    mapping.json's `null` means the source does not carry the model, so it is not looked up.
    """
    explicit = (mapping.get(source) or {}).get(entry["id"], ...)
    if explicit is not ...:
        return (explicit["id"] if isinstance(explicit, dict) else explicit), True
    provider = entry["provider"]
    if source == "openrouter":
        return OPENROUTER_PREFIX[provider] + entry["id"], False
    return LITELLM_PREFIX[provider] + entry["id"], False


def _catalogue_prices(entry: dict) -> dict[str, float]:
    if "input_price" in entry:  # an embedding model
        price = entry.get("input_price")
        return {"input_per_mtok": float(price)} if isinstance(price, (int, float)) else {}
    pricing = entry.get("pricing") or {}
    return {f: float(pricing[f]) for f in PRICE_FIELDS if isinstance(pricing.get(f), (int, float))}


def _differs(a: float, b: float) -> bool:
    return abs(a - b) > max(PRICE_ABSOLUTE, PRICE_RELATIVE * max(a, b))


def _acknowledged(known: dict, model: str, source: str, price_field: str, value: float) -> bool:
    for ack in known.get("prices") or []:
        if (
            ack.get("model") == model
            and ack.get("source") == source
            and ack.get("field") == price_field
            and isinstance(ack.get("value"), (int, float))
            and not _differs(float(ack["value"]), value)
        ):
            return True
    return False


def check_prices(
    catalog: dict,
    sources: dict[str, dict | None],
    mapping: dict,
    known: dict,
    today: dt.date,
) -> list[Finding]:
    """The catalogue's per-token prices beside each third-party list's.

    `sources` holds the parsed answers (`openrouter`, `litellm`), or None for one not reached.
    """
    findings: list[Finding] = []
    tables = {
        "openrouter": openrouter_prices(sources["openrouter"])
        if sources.get("openrouter")
        else None,
        "litellm": litellm_prices(sources["litellm"]) if sources.get("litellm") else None,
    }
    for source, table in tables.items():
        if table is None:
            findings.append(
                Finding(
                    INFO,
                    "source-unread",
                    f"source-unread:{source}",
                    f"{SOURCE_NAMES[source]}: not reached, its prices were not compared",
                )
            )
    pages = mapping.get("pricing_pages") or {}
    entries = [m for m in cloud_models(catalog) if not m.get("retired")] + cloud_embeddings(catalog)
    # One row per model and field, with each source's figure, so the summary shows a table.
    rows: dict[tuple[str, str], dict] = {}
    for entry in entries:
        ours = _catalogue_prices(entry)
        if not ours:
            continue  # priced per minute or per page only: no third-party figure to compare
        for source, table in tables.items():
            if table is None:
                continue
            if source == "openrouter" and "input_price" in entry:
                continue  # OpenRouter's model list carries no embedding models
            look_up, named = third_party_id(source, entry, mapping)
            if look_up is None:
                continue
            theirs = table.get(look_up)
            if theirs is not None and source == "litellm":
                if theirs.get("litellm_provider") != LITELLM_PROVIDER[entry["provider"]]:
                    theirs = None
            if theirs is None:
                findings.append(
                    Finding(
                        INFO,
                        "unmatched",
                        f"unmatched:{source}:{entry['id']}",
                        f"{entry['id']}: not found in {SOURCE_NAMES[source]} as `{look_up}`",
                        "Add its id there to mapping.json, or `null` if the list does not carry it."
                        if not named
                        else "mapping.json names an id the list no longer has.",
                        entry["provider"],
                        entry["id"],
                    )
                )
                continue
            # OpenRouter's `expiration_date`, LiteLLM's `deprecation_date`: a retirement the
            # provider's own list may not carry (Gemini's carries none).
            end = _day(theirs.get("expiration_date") or theirs.get("deprecation_date"))
            if end:
                findings += _retirement(
                    entry["provider"],
                    entry["id"],
                    entry,
                    {"deprecated": False, "retires": end},
                    today,
                    SOURCE_NAMES[source],
                    known,
                )
            # OpenRouter keeps its prices under `pricing`, LiteLLM beside the other fields.
            figures = (theirs.get("pricing") or {}) if source == "openrouter" else theirs
            for price_field, our_value in ours.items():
                their_value = _per_million(figures.get(THIRD_PARTY_FIELDS[source][price_field]))
                if their_value is None:
                    continue
                row = rows.setdefault(
                    (entry["id"], price_field),
                    {
                        "model": entry["id"],
                        "provider": entry["provider"],
                        "field": PRICE_FIELDS[price_field],
                        "catalogue": our_value,
                    },
                )
                row[source] = their_value
                if not _differs(our_value, their_value):
                    continue
                if _acknowledged(known, entry["id"], source, price_field, their_value):
                    row[source + "_ack"] = True
                    continue
                findings.append(
                    Finding(
                        WARN,
                        "price",
                        f"price:{source}:{entry['id']}:{price_field}:{their_value:g}",
                        f"{entry['id']}: {PRICE_FIELDS[price_field]} ${our_value:g} in the "
                        f"catalogue, ${their_value:g} in {SOURCE_NAMES[source]}",
                        "To confirm on the provider's page"
                        + (f" ({pages[entry['provider']]})" if entry["provider"] in pages else "")
                        + ". The third-party figure is a signal, never a price to copy.",
                        entry["provider"],
                        entry["id"],
                        {
                            "field": PRICE_FIELDS[price_field],
                            "catalogue": our_value,
                            "source": SOURCE_NAMES[source],
                            "theirs": their_value,
                        },
                    )
                )
    findings.append(
        Finding(INFO, "price-table", "price-table", "", row={"rows": list(rows.values())})
    )
    return findings


# ---------------------------------------------------------------------------------------------
# The report


def actionable(findings: list[Finding]) -> list[Finding]:
    return [f for f in findings if f.level in (DUE, WARN)]


def fingerprint(findings: list[Finding]) -> list[str]:
    return sorted({f.key for f in actionable(findings)})


MARKER = re.compile(r"<!-- model-watch (\{.*?\}) -->", re.S)


def previous_keys(body: str) -> list[str] | None:
    """The finding keys an issue's body recorded, or None when it records none."""
    match = MARKER.search(body or "")
    if not match:
        return None
    try:
        keys = json.loads(match.group(1)).get("keys")
    except (ValueError, AttributeError):
        return None
    return [k for k in keys if isinstance(k, str)] if isinstance(keys, list) else None


def decide(findings: list[Finding], previous: dict | None) -> dict:
    """What the report job does with the one issue.

    `previous` is the open issue ({"number", "body"}) or None. Returns the action (`create`,
    `comment` (edit the body and comment, since the findings changed), `edit` (the body only,
    nothing new to notify), `close`, `none`) and the keys added and resolved.
    """
    keys = fingerprint(findings)
    if not keys:
        return {"action": "close" if previous else "none", "added": [], "resolved": []}
    if previous is None:
        return {"action": "create", "added": keys, "resolved": []}
    before = previous_keys(previous.get("body", "")) or []
    added = [k for k in keys if k not in before]
    resolved = [k for k in before if k not in keys]
    return {
        "action": "comment" if added or resolved else "edit",
        "added": added,
        "resolved": resolved,
    }


def _cell(text) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def _money(value) -> str:
    return "" if value is None else f"${value:g}"


SECTIONS = (
    ("note", "Dated notes in the catalogue"),
    ("gone", "Catalogued models the providers no longer list"),
    ("retiring", "Retirements announced"),
    ("price", "Prices to confirm on the provider's page"),
    ("new", "New in the providers' lists"),
    ("baseline", "Lists of models already looked at, not yet seeded"),
    ("list-unread", "Model lists not read"),
    ("api-note", "Release notes that touch the calls Kalamu makes"),
    ("notes-unread", "Release notes not read"),
)


def render(
    findings: list[Finding],
    additions: dict[str, dict[str, str]],
    catalog: dict,
    today: dt.date,
    mapping: dict,
    run_url: str = "",
    for_issue: bool = False,
) -> str:
    """The report as Markdown: the job summary, or the issue's body."""
    out = []
    due = [f for f in findings if f.level == DUE]
    warn = [f for f in findings if f.level == WARN]
    info = [f for f in findings if f.level == INFO and f.kind != "price-table"]
    out.append("## Model list: changes to check" if not for_issue else "")
    out.append(
        f"Checked {today.isoformat()} against `crates/catalog/catalog.json` revision "
        f"{catalog.get('revision', '?')} (prices checked {catalog.get('updated', '?')})."
        + (f" Run: {run_url}" if run_url else "")
    )
    out.append("")
    if due or warn:
        out.append(
            f"**{len(due)} due, {len(warn)} to look at.** Nothing here changes the catalogue: "
            "each finding is checked on the provider's own page and the catalogue changed by "
            "a pull request (docs/development.md, *The model list*)."
        )
    else:
        out.append("**Nothing to look at.**")
    out.append("")
    for kind, heading in SECTIONS:
        items = [f for f in due + warn if f.kind == kind]
        if not items:
            continue
        out.append(f"### {heading}")
        out.append("")
        if kind == "note":
            out.append("| Model | When | Note |")
            out.append("| --- | --- | --- |")
            for f in items:
                level = "**due**" if f.level == DUE else "soon"
                out.append(
                    f"| `{f.model}` | {level}: {f.row['date']} ({f.row['when']}) | "
                    f"{_cell(f.row['note'])} |"
                )
        elif kind == "price":
            out.append(
                "Dollars per million tokens. A third-party figure is a signal that the price "
                "may have moved, never a price to copy: confirm on the provider's page below. "
                "A difference that turns out to be the list's own (a blended or tiered figure) "
                "goes into known.json's `prices`, and is not reported again while the figure "
                "stays the same."
            )
            out.append("")
            out.append("| Model | Price | Catalogue | OpenRouter | LiteLLM |")
            out.append("| --- | --- | --- | --- | --- |")
            grouped: dict[tuple[str, str], dict] = {}
            for f in items:
                row = grouped.setdefault(
                    (f.model, f.row["field"]), {"catalogue": f.row["catalogue"]}
                )
                row[f.row["source"]] = f.row["theirs"]
            for (model, price), row in grouped.items():
                out.append(
                    f"| `{model}` | {price} | {_money(row['catalogue'])} | "
                    f"{_money(row.get('OpenRouter'))} | {_money(row.get('LiteLLM'))} |"
                )
        else:
            if kind == "api-note":
                out.append(
                    "Entries newer than `read_through` in `scripts/model-watch/api.json` that "
                    "name something Kalamu sends or one of its models, or speak of a "
                    "deprecation or a breaking change. Read each against "
                    "`crates/providers/`; then set the provider's `read_through` to the newest "
                    "entry's day, which closes them."
                )
                out.append("")
            for f in items:
                level = "**due** " if f.level == DUE else ""
                out.append(f"- {level}{_cell(f.title)}. {_cell(f.detail)}".rstrip())
        out.append("")
    links = mapping.get("pricing_pages") or {}
    deprecations = mapping.get("deprecation_pages") or {}
    concerned = sorted(
        {f.provider for f in due + warn if f.kind in ("note", "price", "gone", "retiring", "new")},
        key=CLOUD.index,
    )
    page_lines = []
    for provider in concerned:
        parts = []
        if provider in links:
            parts.append(f"[prices]({links[provider]})")
        if provider in deprecations:
            parts.append(f"[deprecations]({deprecations[provider]})")
        if parts:
            page_lines.append(f"- {PROVIDER_NAMES[provider]}: {', '.join(parts)}")
    if page_lines:
        out.append("### The providers' own pages")
        out.append("")
        out += page_lines
        out.append("")
    if not for_issue:
        table = next((f for f in findings if f.kind == "price-table"), None)
        rows = table.row["rows"] if table else []
        if rows:
            out.append("### Every price compared")
            out.append("")
            out.append("<details><summary>The table</summary>")
            out.append("")
            out.append(
                "Dollars per million tokens. *ack*: a difference known.json records as looked "
                "at. Models priced per minute or per page have no per-token figure to compare."
            )
            out.append("")
            out.append("| Model | Price | Catalogue | OpenRouter | LiteLLM |")
            out.append("| --- | --- | --- | --- | --- |")
            for r in rows:
                cells = []
                for source in ("openrouter", "litellm"):
                    value = r.get(source)
                    mark = ""
                    if value is not None and _differs(r["catalogue"], value):
                        mark = " (ack)" if r.get(source + "_ack") else " **differs**"
                    cells.append(_money(value) + mark)
                out.append(
                    f"| `{r['model']}` | {r['field']} | {_money(r['catalogue'])} | "
                    f"{cells[0]} | {cells[1]} |"
                )
            out.append("")
            out.append("</details>")
            out.append("")
    if info:
        out.append("### Not checked")
        out.append("")
        for f in info:
            out.append(f"- {_cell(f.title)}. {_cell(f.detail)}".rstrip(". ") + ".")
        out.append("")
    if additions:
        out.append("### Ready to paste into known.json")
        out.append("")
        out.append(
            "The ids below are listed by the providers and named neither by the catalogue nor "
            "by `scripts/model-watch/known.json`. Those to decline go under "
            "`providers.<provider>.ids` with the reason in place of the placeholder (or a "
            "`patterns` entry for a family); those worth adding go into the catalogue instead. "
            "A provider seen for the first time also needs `seeded_on`."
        )
        out.append("")
        block = json.dumps(additions, indent=2, ensure_ascii=False)
        if for_issue:
            out.append("<details><summary>The ids, as JSON</summary>")
            out.append("")
        out.append("```json")
        out.append(block)
        out.append("```")
        if for_issue:
            out.append("")
            out.append("</details>")
        out.append("")
    text = "\n".join(out).lstrip("\n")
    if for_issue:
        marker = json.dumps({"keys": fingerprint(findings)}, separators=(",", ":"))
        text = _fit(text, 60_000) + f"\n<!-- model-watch {marker} -->\n"
    return text


def _fit(text: str, limit: int) -> str:
    """An issue's body is limited to 65,536 characters; the run's summary holds the rest."""
    if len(text) <= limit:
        return text
    return text[:limit].rsplit("\n", 1)[0] + "\n\n(Cut short: the run's summary holds the rest.)\n"


def render_comment(decision: dict, findings: list[Finding], run_url: str) -> str:
    titles = {f.key: f.title for f in actionable(findings)}
    out = ["The findings changed" + (f" ({run_url})" if run_url else "") + "."]
    if decision["added"]:
        out.append("")
        out.append("New:")
        out += [f"- {_cell(titles.get(k, k))}" for k in decision["added"]]
    if decision["resolved"]:
        out.append("")
        out.append("No longer found:")
        out += [f"- `{k}`" for k in decision["resolved"]]
    out.append("")
    out.append("The description holds the full list.")
    return "\n".join(out) + "\n"


def digest(keys: list[str]) -> str:
    return hashlib.sha256("\n".join(keys).encode()).hexdigest()[:16]
