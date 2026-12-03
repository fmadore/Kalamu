"""The providers' release notes, read for what touches the calls Kalamu makes.

The model lists say which models exist; they say nothing of an endpoint, a header or a request
field that changes or goes away. Each provider publishes those changes in its release notes, so
the model watch reads them every day (docs/decisions/2026-12-02-api-release-notes-watched.md):

- `parse` cuts a page into dated entries (`Entry`): Anthropic's and Google's Markdown notes, one
  entry per bullet under a date; OpenAI's Markdown changelog, one entry per dated section;
  Mistral's page, whose entries sit in the data the page carries for its script.
- `check_notes_pages` keeps the entries newer than the day api.json says the notes were last
  read through, and reports each one that names something Kalamu sends (`sends`, held to the
  provider's code by a test), a word for what it relies on (`words`), or a catalogued model, or
  that speaks of a deprecation, a retirement or a breaking change.

Like analysis.py, nothing here reaches the network or the clock. A page's text is untrusted: a
finding quotes at most a sentence of it, as plain text, with mentions and links made inert.
"""

from __future__ import annotations

import datetime as dt
import hashlib
import html
import json
import re
from dataclasses import dataclass

import analysis
from analysis import CLOUD, INFO, PROVIDER_NAMES, WARN, Finding

# An entry that speaks of one of these is reported even when it names nothing Kalamu sends: a
# change that refuses requests may not name the field it refuses.
CHANGE_WORDS = re.compile(
    r"deprecat|retir(?:e|ed|es|ing|ement)\b|sunset|shut(?:s|ting)? down|breaking|can break|"
    r"will be removed|end of life",
    re.I,
)

# A finding quotes at most this much of an entry.
QUOTE_CHARACTERS = 240

# A page that yields no dated entry has changed its layout, which blinds the check: reported.
# One that yields entries, all older than this many days, may have moved: reported too.
STALE_DAYS = 120


@dataclass
class Entry:
    day: dt.date
    text: str
    anchor: str = ""


# ---------------------------------------------------------------------------------------------
# Reading a page

def _month_number(word: str) -> int | None:
    """A month's number from its name or the start of it: `November`, `Nov`, `Sept`."""
    word = word.lower().rstrip(".")
    if len(word) < 3:
        return None
    for name, number in analysis.MONTHS.items():
        if name.startswith(word):
            return number
    return None


_MONTH = r"([A-Za-z]{3,9})\.?"


def _date(month: str, day: str, year: str) -> dt.date | None:
    number = _month_number(month)
    if not number:
        return None
    try:
        return dt.date(int(year), number, int(day))
    except ValueError:
        return None


_HEADING_DAY = re.compile(r"^#{2,4}\s+" + _MONTH + r"\s+(\d{1,2}),?\s+(\d{4})\b", re.I)
_HEADING_MONTH = re.compile(r"^#{2,3}\s+" + _MONTH + r",?\s+(\d{4})\s*$", re.I)
_HEADING_SHORT_DAY = re.compile(r"^#{3,4}\s+" + _MONTH + r"\s+(\d{1,2})\s*$", re.I)
_HEADING = re.compile(r"^#{1,6}\s")
_BULLET = re.compile(r"^[*-]\s+")


def _anchor(line: str) -> str:
    match = re.search(r'\{%\s*id="([^"]+)"', line)
    return match.group(1) if match else ""


def parse_markdown_bullets(text: str) -> list[Entry]:
    """Anthropic's and Google's notes: `## December 2, 2026`, then one bullet per change."""
    entries: list[Entry] = []
    day: dt.date | None = None
    anchor = ""
    current: list[str] | None = None

    def close():
        nonlocal current
        if current is not None and day is not None:
            entries.append(Entry(day, " ".join(current), anchor))
        current = None

    for line in text.splitlines():
        heading = _HEADING_DAY.match(line)
        if heading:
            close()
            day = _date(*heading.groups())
            anchor = _anchor(line)
            continue
        if _HEADING.match(line):
            close()
            day = None
            continue
        if day is None:
            continue
        if _BULLET.match(line):
            close()
            current = [_BULLET.sub("", line).strip()]
        elif current is not None and line.strip():
            current.append(line.strip())
    close()
    return entries


def parse_markdown_sections(text: str) -> list[Entry]:
    """OpenAI's changelog: `## November, 2026`, then `### Nov 24` per change, its tags first."""
    entries: list[Entry] = []
    year: str | None = None
    day: dt.date | None = None
    current: list[str] = []

    def close():
        nonlocal current
        if day is not None and current:
            entries.append(Entry(day, " ".join(current)))
        current = []

    for line in text.splitlines():
        month = _HEADING_MONTH.match(line)
        if month:
            close()
            day = None
            year = month.group(2)
            continue
        short = _HEADING_SHORT_DAY.match(line)
        if short and year:
            close()
            day = _date(short.group(1), short.group(2), year)
            continue
        full = _HEADING_DAY.match(line)
        if full:
            close()
            day = _date(*full.groups())
            continue
        if _HEADING.match(line):
            close()
            day = None
            continue
        if day is not None and line.strip():
            current.append(line.strip())
    close()
    return entries


_MISTRAL_ENTRY = re.compile(
    r'\{"id":\d+,"title":"((?:[^"\\]|\\.)*)","slug":"(\d{4})-(\d{2})-(\d{2})[^"]*"'
)
_MISTRAL_TEXT = re.compile(r'"text":"((?:[^"\\]|\\.)*)"')


def _json_string(raw: str) -> str:
    try:
        return json.loads(f'"{raw}"')
    except ValueError:
        return raw


def parse_mistral(page: str) -> list[Entry]:
    """Mistral's notes: each entry is an object in the data the page carries for its script,
    with a title, a slug that starts with its date, and its body as a tree of text nodes."""
    data = page.replace('\\"', '"')
    found = list(_MISTRAL_ENTRY.finditer(data))
    entries: list[Entry] = []
    seen: set[str] = set()
    for index, match in enumerate(found):
        end = found[index + 1].start() if index + 1 < len(found) else len(data)
        title = _json_string(match.group(1))
        try:
            day = dt.date(int(match.group(2)), int(match.group(3)), int(match.group(4)))
        except ValueError:
            continue
        if (title, day) in seen:
            continue
        seen.add((title, day))
        body = " ".join(
            _json_string(t) for t in _MISTRAL_TEXT.findall(data[match.end() : end])
        )
        entries.append(Entry(day, f"{title}. {body}".strip()))
    return entries


PARSERS = {
    "markdown-bullets": parse_markdown_bullets,
    "markdown-sections": parse_markdown_sections,
    "mistral": parse_mistral,
}


def parse(form: str, page: str) -> list[Entry]:
    return PARSERS[form](page)


# ---------------------------------------------------------------------------------------------
# Matching an entry


def _plain(text: str) -> str:
    """An entry as plain text: links reduced to their words, markup and tags taken out."""
    text = html.unescape(text)
    text = re.sub(r"<[^>]+>", " ", text)
    text = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"\{%.*?%\}", " ", text)
    text = text.replace("**", "").replace("__", "")
    return re.sub(r"\s+", " ", text).strip()


def quote(text: str) -> str:
    """The start of an entry, safe to put in an issue: no mention, no link, no markup."""
    text = _plain(text)
    if len(text) > QUOTE_CHARACTERS:
        text = text[:QUOTE_CHARACTERS].rsplit(" ", 1)[0].rstrip(".,;:") + " (…)"
    text = text.replace("@", "@\u200b")
    text = re.sub(r"https?://", "", text)
    return re.sub(r"[`<>\[\]]", "", text)


def _term_pattern(term: str) -> re.Pattern:
    """A term matched whole: `effort` not inside `efforts`, `/v1/files` not inside a longer
    path's word."""
    return re.compile(r"(?<![\w-])" + re.escape(term) + r"(?![\w-])", re.I)


def terms_for(provider: str, config: dict, catalog: dict) -> list[str]:
    """What an entry is matched against: what Kalamu sends, the words for what it relies on,
    and each catalogued model's id and name (retired ones aside)."""
    terms = []
    for term in config.get("sends", []):
        terms.append(term)
        # Google's notes write `thinking_level` for the `thinkingLevel` Kalamu sends.
        if re.fullmatch(r"[a-z]+(?:[A-Z][a-z0-9]*)+", term):
            terms.append(re.sub(r"(?=[A-Z])", "_", term).lower())
    terms += list(config.get("words", []))
    for model_id, entry in analysis.catalogued_ids(catalog, provider).items():
        if entry.get("status") == "retired" or entry.get("retired"):
            continue
        terms.append(model_id)
        if entry.get("name"):
            terms.append(entry["name"])
    return list(dict.fromkeys(t for t in terms if t))


def matches(text: str, terms: list[str]) -> list[str]:
    plain = _plain(text)
    return [t for t in terms if _term_pattern(t).search(plain)]


def entry_key(provider: str, entry: Entry) -> str:
    digest = hashlib.sha256(_plain(entry.text)[:400].encode()).hexdigest()[:10]
    return f"api-note:{provider}:{entry.day.isoformat()}:{digest}"


# ---------------------------------------------------------------------------------------------
# The check


def check_notes_pages(
    pages: dict[str, dict], api: dict, catalog: dict, today: dt.date
) -> list[Finding]:
    """Findings for every provider's notes.

    `pages` maps a provider to what `watch.py fetch-notes` wrote: `{"status": "ok", "text"}` or
    `{"status": "error", "error"}`; a provider missing from it was not fetched this run.
    """
    findings: list[Finding] = []
    providers = api.get("providers", {})
    for provider in CLOUD:
        config = providers.get(provider)
        if not config:
            continue
        name = PROVIDER_NAMES[provider]
        page = pages.get(provider)
        if page is None:
            continue
        if page.get("status") != "ok":
            findings.append(
                Finding(
                    INFO,
                    "notes-unread",
                    f"notes-unread:{provider}",
                    f"{name}'s release notes not read",
                    page.get("error", page.get("status", "")),
                    provider,
                )
            )
            continue
        entries = parse(config["form"], page.get("text", ""))
        if not entries:
            findings.append(
                Finding(
                    WARN,
                    "notes-unread",
                    f"notes-layout:{provider}",
                    f"{name}'s release notes read, but no dated entry found",
                    f"The page's layout has changed and the check is blind until "
                    f"`notes.py` reads it again: {config['url']}",
                    provider,
                )
            )
            continue
        newest = max(e.day for e in entries)
        if (today - newest).days > STALE_DAYS:
            findings.append(
                Finding(
                    WARN,
                    "notes-unread",
                    f"notes-stale:{provider}",
                    f"{name}'s release notes have nothing since {newest.isoformat()}",
                    f"The notes may have moved to another page: {config['url']}",
                    provider,
                )
            )
        read_through = config.get("read_through")
        since = dt.date.fromisoformat(read_through) if read_through else None
        terms = terms_for(provider, config, catalog)
        quiet = 0
        for entry in entries:
            if since is not None and entry.day <= since:
                continue
            found = matches(entry.text, terms)
            change = bool(CHANGE_WORDS.search(_plain(entry.text)))
            if not found and not change:
                quiet += 1
                continue
            why = []
            if found:
                why.append("names " + ", ".join(f"`{t}`" for t in found[:8]))
            if change:
                why.append("speaks of a deprecation, a removal or a migration")
            link = config["url"].removesuffix(".md")
            if entry.anchor:
                link += "#" + entry.anchor
            findings.append(
                Finding(
                    WARN,
                    "api-note",
                    entry_key(provider, entry),
                    f"{name}, {entry.day.isoformat()}: {quote(entry.text)}",
                    f"It {' and '.join(why)}. Read it: {link}",
                    provider,
                    row={"day": entry.day.isoformat(), "terms": found, "change": change},
                )
            )
        if quiet:
            findings.append(
                Finding(
                    INFO,
                    "notes-quiet",
                    f"notes-quiet:{provider}",
                    f"{name}: {quiet} newer {'entry' if quiet == 1 else 'entries'} naming "
                    "nothing Kalamu sends",
                    f"Not reported; read them on {config['url'].removesuffix('.md')} if in doubt",
                    provider,
                )
            )
    return findings
