"""The release notes check's tests, offline: python3 -m unittest discover -s scripts/model-watch

fixtures/notes/ holds small invented pages in each provider's layout (Anthropic's and Google's
Markdown, OpenAI's Markdown changelog, Mistral's page with its entries in the script's data).
No test reaches the network.
"""

from __future__ import annotations

import copy
import datetime as dt
import json
import re
import tempfile
import unittest
from pathlib import Path

import analysis
import notes
import watch

HERE = Path(__file__).resolve().parent
FIXTURES = HERE / "fixtures"
NOTES = FIXTURES / "notes"
ROOT = HERE.parent.parent

CATALOG = json.loads((FIXTURES / "catalog.json").read_text(encoding="utf-8"))
DAY = dt.date(2026, 12, 2)

PAGES = {
    "anthropic": ("anthropic.md", "markdown-bullets"),
    "gemini": ("gemini.md", "markdown-bullets"),
    "openai": ("openai.md", "markdown-sections"),
    "mistral": ("mistral.html", "mistral"),
}

API = {
    "providers": {
        "anthropic": {
            "url": "https://example.org/anthropic.md",
            "form": "markdown-bullets",
            "read_through": "2026-10-31",
            "sends": ["anthropic-version", "effort"],
            "words": ["Messages API"],
        },
        "gemini": {
            "url": "https://example.org/gemini",
            "form": "markdown-bullets",
            "read_through": "2026-11-30",
            "sends": ["thinkingLevel", "batchGenerateContent"],
            "words": [],
        },
        "openai": {
            "url": "https://example.org/openai.md",
            "form": "markdown-sections",
            "read_through": "2026-11-01",
            "sends": ["v1/responses"],
            "words": [],
        },
        "mistral": {
            "url": "https://example.org/mistral",
            "form": "mistral",
            "read_through": None,
            "sends": ["table_format"],
            "words": [],
        },
    }
}


def page(provider: str) -> str:
    return (NOTES / PAGES[provider][0]).read_text(encoding="utf-8")


def ok_pages() -> dict:
    return {p: {"status": "ok", "text": page(p)} for p in PAGES}


class Parse(unittest.TestCase):
    def entries(self, provider):
        return notes.parse(PAGES[provider][1], page(provider))

    def test_bullets_under_dated_headings(self):
        entries = self.entries("anthropic")
        self.assertEqual(
            [e.day.isoformat() for e in entries],
            ["2026-12-01", "2026-12-01", "2026-11-20", "2026-11-20", "2026-10-21"],
        )
        # A bullet's following lines belong to it; a bullet under another heading is no entry.
        self.assertIn("January 22, 2027", entries[3].text)
        self.assertFalse(any("Not under a date" in e.text for e in entries))

    def test_google_anchors(self):
        entries = self.entries("gemini")
        self.assertEqual(len(entries), 3)
        self.assertEqual(entries[0].anchor, "12-02-2026")
        self.assertIn("gemini-a", entries[0].text)

    def test_openai_months_and_short_days(self):
        entries = self.entries("openai")
        self.assertEqual(
            [e.day.isoformat() for e in entries],
            ["2026-12-01", "2026-11-24", "2026-11-03", "2026-09-09"],
        )
        self.assertTrue(entries[0].text.startswith("Feature · Model: gpt-x · API: v1/responses"))

    def test_mistral_entries_from_the_pages_data_once_each(self):
        entries = self.entries("mistral")
        self.assertEqual(
            [e.day.isoformat() for e in entries], ["2026-11-25", "2026-11-10", "2026-10-06"]
        )
        self.assertIn("v1/ocr endpoint's table_format", entries[0].text)

    def test_a_page_in_another_layout_has_no_entries(self):
        self.assertEqual(notes.parse("markdown-bullets", "<html><p>Hello</p></html>"), [])
        self.assertEqual(notes.parse("mistral", page("anthropic")), [])


class Match(unittest.TestCase):
    def test_whole_terms_only(self):
        self.assertEqual(notes.matches("The effort parameter", ["effort"]), ["effort"])
        self.assertEqual(notes.matches("Our efforts continue", ["effort"]), [])
        self.assertEqual(notes.matches("API: v1/responses", ["v1/responses"]), ["v1/responses"])
        self.assertEqual(notes.matches("v1/responses-beta", ["v1/responses"]), [])

    def test_a_camel_case_field_also_matches_snake_case(self):
        terms = notes.terms_for("gemini", API["providers"]["gemini"], CATALOG)
        self.assertIn("thinking_level", terms)
        self.assertIn("batch_generate_content", terms)

    def test_catalogued_models_are_terms_retired_ones_not(self):
        catalog = copy.deepcopy(CATALOG)
        for model in catalog["models"]:
            if model["id"] == "gpt-dying":
                model["retired"] = True
        terms = notes.terms_for("openai", API["providers"]["openai"], catalog)
        self.assertIn("gpt-x", terms)
        self.assertIn("text-embedding-3-small", terms)
        self.assertNotIn("gpt-dying", terms)

    def test_quote_is_inert(self):
        text = "See [the page](https://example.org/x) and ask @someone about `<b>`. " + "word " * 80
        quoted = notes.quote(text)
        self.assertNotIn("@someone", quoted)
        self.assertNotIn("https://", quoted)
        self.assertNotIn("example.org/x", quoted)
        self.assertFalse(re.search(r"[`<>\[\]]", quoted))
        self.assertTrue(quoted.endswith(" (…)"))
        self.assertLessEqual(len(quoted), notes.QUOTE_CHARACTERS + 4)


class Check(unittest.TestCase):
    def findings(self, pages=None, api=None, today=DAY):
        return notes.check_notes_pages(
            ok_pages() if pages is None else pages, api or API, CATALOG, today
        )

    def by_provider(self, findings, provider, kind="api-note"):
        return [f for f in findings if f.provider == provider and f.kind == kind]

    def test_newer_entries_that_touch_kalamu(self):
        findings = self.findings()
        anthropic = self.by_provider(findings, "anthropic")
        days = [f.row["day"] for f in anthropic]
        # The request size names the Messages API, effort names a sent field and a model, the
        # deprecation is reported for its words; the analytics endpoint names nothing.
        self.assertEqual(days, ["2026-12-01", "2026-12-01", "2026-11-20"])
        self.assertEqual(anthropic[1].row["terms"], ["effort", "claude-x-5-5"])
        self.assertTrue(anthropic[2].row["change"])
        self.assertTrue(all(f.level == analysis.WARN for f in anthropic))
        # Older than read_through: the version entry of 21 October is not reported.
        self.assertFalse(any("2026-10-21" in f.title for f in findings))
        quiet = self.by_provider(findings, "anthropic", "notes-quiet")
        self.assertEqual(len(quiet), 1)
        self.assertEqual(quiet[0].level, analysis.INFO)
        self.assertIn("1 newer entry", quiet[0].title)

    def test_google_matches_snake_case_and_links_the_day(self):
        gemini = self.by_provider(self.findings(), "gemini")
        self.assertEqual(len(gemini), 1)
        self.assertEqual(gemini[0].row["terms"], ["thinking_level", "gemini-a"])
        self.assertIn("https://example.org/gemini#12-02-2026", gemini[0].detail)

    def test_openai_endpoint_tags_and_deprecations(self):
        openai = self.by_provider(self.findings(), "openai")
        self.assertEqual([f.row["day"] for f in openai], ["2026-12-01", "2026-11-03"])
        self.assertTrue(openai[1].row["change"])
        self.assertEqual(openai[1].row["terms"], [])
        # The link is the page people read, not its Markdown copy.
        self.assertIn("https://example.org/openai ", openai[0].detail + " ")

    def test_no_read_through_reads_everything(self):
        mistral = self.by_provider(self.findings(), "mistral")
        self.assertEqual([f.row["day"] for f in mistral], ["2026-11-25", "2026-10-06"])

    def test_keys_are_stable_and_distinct(self):
        first = [f.key for f in self.findings()]
        second = [f.key for f in self.findings()]
        self.assertEqual(first, second)
        self.assertEqual(len(first), len(set(first)))
        self.assertTrue(all(":" in k for k in first))

    def test_reading_through_closes_the_findings(self):
        api = copy.deepcopy(API)
        for config in api["providers"].values():
            config["read_through"] = "2026-12-02"
        self.assertEqual(analysis.actionable(self.findings(api=api)), [])

    def test_a_page_not_read_is_info_a_blind_one_warns(self):
        pages = ok_pages()
        pages["openai"] = {"status": "error", "error": "HTTP 503"}
        pages["gemini"] = {"status": "ok", "text": "<html>A new layout</html>"}
        del pages["mistral"]
        findings = self.findings(pages=pages)
        unread = {f.provider: f for f in findings if f.kind == "notes-unread"}
        self.assertEqual(unread["openai"].level, analysis.INFO)
        self.assertEqual(unread["gemini"].level, analysis.WARN)
        self.assertIn("no dated entry", unread["gemini"].title)
        self.assertNotIn("mistral", unread)
        self.assertEqual(self.by_provider(findings, "mistral"), [])

    def test_notes_that_stop_moving_warn(self):
        findings = self.findings(today=dt.date(2027, 6, 1))
        stale = [f for f in findings if f.key.startswith("notes-stale:")]
        self.assertEqual({f.provider for f in stale}, set(PAGES))

    def test_the_report_has_its_section(self):
        findings = self.findings()
        text = analysis.render(findings, {}, CATALOG, DAY, {}, for_issue=True)
        self.assertIn("### Release notes that touch the calls Kalamu makes", text)
        self.assertIn("read_through", text)
        self.assertNotIn("@someone", text)
        decision = analysis.decide(findings, None)
        self.assertEqual(decision["action"], "create")


class Fetch(unittest.TestCase):
    def test_no_key_and_errors_said_plainly(self):
        calls = []

        def get_text(url, headers):
            calls.append((url, headers))
            return "# Notes"

        result = watch.fetch_notes({"url": "https://example.org/notes.md"}, get_text)
        self.assertEqual(result, {"status": "ok", "text": "# Notes"})
        url, headers = calls[0]
        self.assertEqual(url, "https://example.org/notes.md")
        self.assertFalse(any(re.search(r"key|auth", h, re.I) for h in headers))

        def refused(url, headers):
            raise watch.FetchError("HTTP 404")

        result = watch.fetch_notes({"url": "https://example.org/notes.md"}, refused)
        self.assertEqual(result, {"status": "error", "error": "HTTP 404"})

    def test_the_report_reads_the_notes_folder(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "notes"
            folder.mkdir()
            for provider, content in ok_pages().items():
                (folder / f"{provider}.json").write_text(json.dumps(content), encoding="utf-8")
            api = Path(tmp) / "api.json"
            api.write_text(json.dumps(API), encoding="utf-8")
            out = Path(tmp) / "out"
            code = watch.main(
                [
                    "report",
                    "--catalog",
                    str(FIXTURES / "catalog.json"),
                    "--notes",
                    str(folder),
                    "--api",
                    str(api),
                    "--today",
                    "2026-12-02",
                    "--out",
                    str(out),
                ]
            )
            self.assertEqual(code, 0)
            issue = (out / "issue.md").read_text(encoding="utf-8")
            self.assertIn("Release notes that touch the calls Kalamu makes", issue)


class CommittedApiJson(unittest.TestCase):
    """api.json as committed, against the providers' code."""

    api = json.loads((HERE / "api.json").read_text(encoding="utf-8"))

    def source(self, provider: str) -> str:
        src = ROOT / "crates" / "providers" / "src"
        shared = ["http.rs", "batch.rs", "embed.rs", "chat_completions.rs"]
        files = [src / f"{provider}.rs", *(src / name for name in shared)]
        files += sorted((src / provider).glob("*.rs"))
        return "\n".join(f.read_text(encoding="utf-8") for f in files if f.exists())

    def test_every_provider_with_a_page_and_a_form(self):
        self.assertEqual(set(self.api["providers"]), set(analysis.CLOUD))
        for provider, config in self.api["providers"].items():
            self.assertTrue(config["url"].startswith("https://"), provider)
            self.assertIn(config["form"], notes.PARSERS, provider)
            if config.get("read_through"):
                dt.date.fromisoformat(config["read_through"])

    def test_what_kalamu_sends_is_in_its_code(self):
        for provider, config in self.api["providers"].items():
            source = self.source(provider)
            for term in config["sends"]:
                looked_for = term.removeprefix("v1") if term.startswith("v1/") else term
                with self.subTest(provider=provider, term=term):
                    self.assertIn(looked_for, source)

    def test_terms_compile_and_are_not_repeated(self):
        for provider, config in self.api["providers"].items():
            terms = config["sends"] + config["words"]
            self.assertEqual(len(terms), len(set(terms)), provider)
            for term in terms:
                notes._term_pattern(term)


if __name__ == "__main__":
    unittest.main()
