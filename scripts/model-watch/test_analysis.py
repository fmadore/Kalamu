"""The model watch's tests, offline: python3 -m unittest discover -s scripts/model-watch

The fixtures are the providers' and the third-party lists' answer shapes, written from their
documentation and trimmed; the catalogue in fixtures/ is invented. No test reaches the network.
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
import watch

HERE = Path(__file__).resolve().parent
FIXTURES = HERE / "fixtures"
ROOT = HERE.parent.parent


def load(name: str):
    return json.loads((FIXTURES / name).read_text(encoding="utf-8"))


CATALOG = load("catalog.json")
DAY = dt.date(2026, 12, 1)

KNOWN = {
    "providers": {
        "gemini": {
            "seeded_on": "2026-11-20",
            "patterns": [{"pattern": ".*-tts(-.*)?", "why": "speech"}],
            "ids": {},
        },
        "openai": {
            "seeded_on": "2026-11-20",
            "patterns": [{"pattern": "(gpt-)?tts-.*", "why": "speech"}],
            "ids": {},
        },
        "anthropic": {"seeded_on": "2026-11-20", "patterns": [], "ids": {}},
        "mistral": {
            "seeded_on": "2026-11-20",
            "patterns": [{"pattern": "codestral-.*", "why": "code"}],
            "ids": {},
        },
    },
    "prices": [],
}

MAPPING = {
    "openrouter": {
        "claude-x-5-5": {"id": "anthropic/claude-x-5.5"},
        "deepseek-new": {"id": None, "why": "another host's price"},
    },
    "litellm": {},
    "pricing_pages": {"gemini": "https://example.org/gemini-pricing"},
    "deprecation_pages": {"gemini": "https://example.org/gemini-deprecations"},
}


def lists() -> dict:
    return {
        "gemini": {
            "status": "ok",
            "models": analysis.normalise_gemini(
                [load("gemini_models_page1.json"), load("gemini_models_page2.json")]
            ),
        },
        "openai": {
            "status": "ok",
            "models": analysis.normalise_openai([load("openai_models.json")]),
        },
        "anthropic": {
            "status": "ok",
            "models": analysis.normalise_anthropic([load("anthropic_models.json")]),
        },
        "mistral": {
            "status": "ok",
            "models": analysis.normalise_mistral([load("mistral_models.json")]),
        },
    }


def sources() -> dict:
    return {"openrouter": load("openrouter_models.json"), "litellm": load("litellm_prices.json")}


def keys(findings, level=None) -> set[str]:
    return {
        f.key for f in findings if f.kind != "price-table" and (level is None or f.level == level)
    }


class Notes(unittest.TestCase):
    def test_dates_and_the_day_they_take_effect(self):
        self.assertEqual(
            analysis.note_dates("Introductory price until 2026-11-30, then $4 / $20."),
            [(dt.date(2026, 11, 30), dt.date(2026, 12, 1), "2026-11-30")],
        )
        self.assertEqual(
            [e for _, e, _ in analysis.note_dates("The price doubles from 1 January 2027.")],
            [dt.date(2027, 1, 1)],
        )
        self.assertEqual(
            [e for _, e, _ in analysis.note_dates("New prices from January 15, 2027.")],
            [dt.date(2027, 1, 15)],
        )
        self.assertEqual(
            [e for _, e, _ in analysis.note_dates("Free until 31 March 2027, then $1.")],
            [dt.date(2027, 4, 1)],
        )

    def test_no_date_or_an_impossible_one(self):
        self.assertEqual(analysis.note_dates("Up to 200k input tokens; $4 / $18 above."), [])
        self.assertEqual(analysis.note_dates("$4 per 1,000 pages."), [])
        self.assertEqual(analysis.note_dates("Changes on 2027-02-30."), [])

    def test_warned_fourteen_days_before_and_due_from_the_day(self):
        def levels(day):
            return {f.key: f.level for f in analysis.check_notes(CATALOG, day)}

        self.assertEqual(levels(dt.date(2026, 11, 16)), {})
        self.assertEqual(
            levels(dt.date(2026, 11, 17)), {"note-soon:gemini-a:2026-12-01": analysis.WARN}
        )
        self.assertEqual(levels(DAY), {"note-due:gemini-a:2026-12-01": analysis.DUE})
        # Passed and still there: still due, under the same key, so no new notification.
        self.assertEqual(
            levels(dt.date(2026, 12, 20)),
            {
                "note-due:gemini-a:2026-12-01": analysis.DUE,
                "note-soon:gemini-b:2027-01-01": analysis.WARN,
            },
        )

    def test_the_real_catalogue_notes_are_read(self):
        catalog = json.loads(
            (ROOT / "crates" / "catalog" / "catalog.json").read_text(encoding="utf-8")
        )
        # Every note's date is a real day, and a note naming a date is found by the check.
        for model in analysis.cloud_models(catalog):
            note = (model.get("pricing") or {}).get("note") or ""
            if re.search(r"\b20\d\d-\d\d-\d\d\b", note):
                self.assertTrue(analysis.note_dates(note), model["id"])
        findings = analysis.check_notes(catalog, dt.date(2026, 12, 1))
        self.assertTrue(all(f.level in (analysis.DUE, analysis.WARN) for f in findings))


class Normalise(unittest.TestCase):
    def test_gemini_drops_the_models_prefix_across_pages(self):
        ids = [m["id"] for m in lists()["gemini"]["models"]]
        self.assertEqual(
            ids,
            [
                "gemini-a",
                "gemini-b",
                "gemini-transcribe",
                "gemini-embedding-2",
                "gemini-c",
                "gemini-c-tts",
                "gemini-a-001",
            ],
        )

    def test_openai_leaves_out_fine_tuned_models_and_reads_the_shutdown(self):
        models = {m["id"]: m for m in lists()["openai"]["models"]}
        self.assertNotIn("ft:gpt-x:example-org::AbC123", models)
        self.assertEqual(models["gpt-dying"]["retires"], "2026-12-20")
        self.assertTrue(models["gpt-dying"]["deprecated"])
        self.assertFalse(models["gpt-x"]["deprecated"])

    def test_anthropic_lifecycle(self):
        models = {m["id"]: m for m in lists()["anthropic"]["models"]}
        self.assertTrue(models["claude-old-5-1"]["deprecated"])
        self.assertEqual(models["claude-old-5-1"]["retires"], "2027-06-01")
        self.assertIsNone(models["claude-x-5-5"]["retires"])

    def test_mistral_aliases_deprecation_and_no_fine_tuned(self):
        models = {m["id"]: m for m in lists()["mistral"]["models"]}
        self.assertNotIn("ft:mistral-small:redacted:abc", models)
        self.assertIn("mistral-large-4-0", models["mistral-large-2611"]["aliases"])
        self.assertEqual(models["mistral-medium-3-5"]["retires"], "2027-04-30")
        self.assertEqual(models["mistral-medium-3-5"]["replacement"], "mistral-large-latest")

    def test_only_ids_names_and_dates_are_kept(self):
        for listing in lists().values():
            for model in listing["models"]:
                self.assertEqual(
                    set(model), {"id", "name", "aliases", "deprecated", "retires", "replacement"}
                )


class Lists(unittest.TestCase):
    def test_gone_new_and_retiring(self):
        findings, additions = analysis.check_lists(CATALOG, lists(), KNOWN, DAY)
        self.assertEqual(
            keys(findings),
            {
                # Not listed: a catalogued model; the retired one is expected to be gone.
                "gone:gemini:gemini-gone",
                # New, once dated snapshots, aliases and patterns are set aside.
                "new:gemini:gemini-c",
                "new:openai:gpt-y",
                "new:anthropic:claude-z-6",
                "new:mistral:magistral-medium-2",
                # OpenAI shuts gpt-dying down on 20 December; the catalogue does not say so.
                "deprecated:OpenAI:gpt-dying",
                "retires:OpenAI:gpt-dying:2026-12-20",
            },
        )
        self.assertEqual(
            {f.key: f.level for f in findings}["gone:gemini:gemini-gone"], analysis.DUE
        )
        self.assertEqual(
            {p: sorted(ids) for p, ids in additions.items()},
            {
                "gemini": ["gemini-c"],
                "openai": ["gpt-y"],
                "anthropic": ["claude-z-6"],
                "mistral": ["magistral-medium-2"],
            },
        )

    def test_an_id_already_looked_at_is_not_reported(self):
        known = copy.deepcopy(KNOWN)
        known["providers"]["openai"]["ids"]["gpt-y"] = "a chat model for code, not added"
        known["providers"]["mistral"]["patterns"].append({"pattern": "magistral-.*", "why": "x"})
        findings, additions = analysis.check_lists(CATALOG, lists(), known, DAY)
        self.assertNotIn("new:openai:gpt-y", keys(findings))
        self.assertNotIn("new:mistral:magistral-medium-2", keys(findings))
        self.assertNotIn("openai", additions)

    def test_a_pattern_never_hides_a_catalogued_model(self):
        known = copy.deepcopy(KNOWN)
        known["providers"]["gemini"]["patterns"].append({"pattern": "gemini-.*", "why": "x"})
        trimmed = lists()
        trimmed["gemini"]["models"] = [
            m for m in trimmed["gemini"]["models"] if m["id"] != "gemini-b"
        ]
        findings, _ = analysis.check_lists(CATALOG, trimmed, known, DAY)
        self.assertIn("gone:gemini:gemini-b", keys(findings))

    def test_an_unseeded_provider_is_one_finding_with_the_block_to_paste(self):
        known = copy.deepcopy(KNOWN)
        known["providers"]["gemini"]["seeded_on"] = None
        known["providers"]["gemini"]["patterns"] = []
        findings, additions = analysis.check_lists(CATALOG, lists(), known, DAY)
        gemini = [f for f in findings if f.provider == "gemini"]
        self.assertEqual({f.key for f in gemini}, {"baseline:gemini", "gone:gemini:gemini-gone"})
        self.assertEqual(sorted(additions["gemini"]), ["gemini-c", "gemini-c-tts"])
        # The key does not count the ids, so a longer list is not news.
        self.assertEqual([f.row["count"] for f in gemini if f.kind == "baseline"], [2])

    def test_a_list_not_read(self):
        unread = lists()
        unread["gemini"] = {"provider": "gemini", "status": "no-key"}
        unread["openai"] = {"provider": "openai", "status": "error", "error": "HTTP 401"}
        unread["anthropic"] = {"provider": "anthropic", "status": "error", "error": "HTTP 503"}
        del unread["mistral"]
        findings, _ = analysis.check_lists(CATALOG, unread, KNOWN, DAY)
        levels = {f.provider: f.level for f in findings}
        self.assertEqual(
            levels,
            {
                "gemini": analysis.INFO,
                "openai": analysis.WARN,  # a refused key needs the maintainer
                "anthropic": analysis.INFO,  # a passing failure does not
                "mistral": analysis.INFO,
            },
        )
        # Nothing is called gone from a list that was not read.
        self.assertFalse([f for f in findings if f.kind == "gone"])

    def test_a_retirement_near_or_passed(self):
        dying = lists()
        later = dt.date(2026, 12, 21)
        findings, _ = analysis.check_lists(CATALOG, dying, KNOWN, later)
        self.assertIn("retired:OpenAI:gpt-dying:2026-12-20", keys(findings, analysis.DUE))
        early = dt.date(2026, 11, 1)
        findings, _ = analysis.check_lists(CATALOG, dying, KNOWN, early)
        self.assertNotIn("retires:OpenAI:gpt-dying:2026-12-20", keys(findings))
        self.assertIn("deprecated:OpenAI:gpt-dying", keys(findings))


class Prices(unittest.TestCase):
    def test_differences_unmatched_and_retirements(self):
        findings = analysis.check_prices(CATALOG, sources(), MAPPING, KNOWN, DAY)
        self.assertEqual(
            keys(findings, analysis.WARN),
            {
                "price:openrouter:gemini-a:input_per_mtok:4",
                "price:openrouter:gemini-a:output_per_mtok:20",
                "price:openrouter:gemini-a:cached_input_per_mtok:0.2",
                "price:litellm:gemini-a:input_per_mtok:4",
                "price:litellm:gemini-a:output_per_mtok:20",
                "price:litellm:gemini-a:cached_input_per_mtok:0.2",
                "price:litellm:mistral-large-4-0:input_per_mtok:0.5",
                "price:litellm:mistral-large-4-0:output_per_mtok:1.5",
                # OpenRouter's expiration_date, the catalogue not marking it.
                "retires:OpenRouter:gpt-dying:2026-12-20",
            },
        )
        self.assertEqual(
            keys(findings, analysis.INFO),
            {
                "unmatched:openrouter:gemini-gone",
                "unmatched:litellm:gemini-gone",
                "unmatched:litellm:gpt-dying",
                "unmatched:openrouter:claude-old-5-1",
                # LiteLLM's entry of that name is Bedrock's, not Anthropic's.
                "unmatched:litellm:claude-old-5-1",
                "unmatched:litellm:deepseek-new",
            },
        )

    def test_what_is_not_compared(self):
        findings = analysis.check_prices(CATALOG, sources(), MAPPING, KNOWN, DAY)
        every = keys(findings)
        # Priced per minute only; retired; mapped to null; a zero price; a local model.
        for model in ("gemini-transcribe", "gemini-old", "whisper-large", "embeddinggemma-2"):
            self.assertFalse([k for k in every if f":{model}" in k], model)
        self.assertNotIn("unmatched:openrouter:deepseek-new", every)
        self.assertFalse([k for k in every if k.startswith("price:openrouter:mistral-medium")])
        # Embedding models are compared with LiteLLM only.
        rows = next(f for f in findings if f.kind == "price-table").row["rows"]
        embed = next(r for r in rows if r["model"] == "gemini-embedding-2")
        self.assertEqual(embed.get("litellm"), 0.2)
        self.assertNotIn("openrouter", embed)

    def test_a_difference_acknowledged_stays_quiet_until_the_figure_moves(self):
        known = copy.deepcopy(KNOWN)
        known["prices"].append(
            {
                "model": "mistral-large-4-0",
                "source": "litellm",
                "field": "input_per_mtok",
                "value": 0.5,
                "why": "the list's own error",
            }
        )
        findings = analysis.check_prices(CATALOG, sources(), MAPPING, known, DAY)
        self.assertNotIn("price:litellm:mistral-large-4-0:input_per_mtok:0.5", keys(findings))
        self.assertIn("price:litellm:mistral-large-4-0:output_per_mtok:1.5", keys(findings))
        moved = sources()
        moved["litellm"]["mistral/mistral-large-4-0"]["input_cost_per_token"] = 6e-07
        findings = analysis.check_prices(CATALOG, moved, MAPPING, known, DAY)
        self.assertIn("price:litellm:mistral-large-4-0:input_per_mtok:0.6", keys(findings))

    def test_a_retirement_acknowledged_stays_quiet_until_the_date_moves(self):
        known = copy.deepcopy(KNOWN)
        known["retirements"] = [
            {
                "model": "gpt-dying",
                "source": "openrouter",
                "date": "2026-12-20",
                "why": "requests route to its successor",
            }
        ]
        findings = analysis.check_prices(CATALOG, sources(), MAPPING, known, DAY)
        self.assertNotIn("retires:OpenRouter:gpt-dying:2026-12-20", keys(findings))
        findings = analysis.check_prices(CATALOG, sources(), MAPPING, known, dt.date(2026, 12, 21))
        self.assertNotIn("retired:OpenRouter:gpt-dying:2026-12-20", keys(findings))
        moved = sources()
        for entry in moved["openrouter"]["data"]:
            if entry["id"] == "openai/gpt-dying":
                entry["expiration_date"] = "2027-01-15"
        findings = analysis.check_prices(CATALOG, moved, MAPPING, known, dt.date(2026, 12, 21))
        self.assertIn("retires:OpenRouter:gpt-dying:2027-01-15", keys(findings))

    def test_a_source_not_reached(self):
        findings = analysis.check_prices(
            CATALOG,
            {"openrouter": None, "litellm": load("litellm_prices.json")},
            MAPPING,
            KNOWN,
            DAY,
        )
        self.assertIn("source-unread:openrouter", keys(findings, analysis.INFO))
        self.assertFalse([k for k in keys(findings) if k.startswith("price:openrouter")])

    def test_tolerance(self):
        self.assertFalse(analysis._differs(0.075, 0.0751))
        self.assertFalse(analysis._differs(2.0, 2.01))
        self.assertTrue(analysis._differs(0.75, 0.825))
        self.assertTrue(analysis._differs(0.01, 0.02))


class Report(unittest.TestCase):
    def all_findings(self, day=DAY):
        findings = analysis.check_notes(CATALOG, day)
        list_findings, additions = analysis.check_lists(CATALOG, lists(), KNOWN, day)
        findings += list_findings
        findings += analysis.check_prices(CATALOG, sources(), MAPPING, KNOWN, day)
        return findings, additions

    def test_one_issue_opened_edited_commented_closed(self):
        findings, additions = self.all_findings()
        self.assertEqual(analysis.decide(findings, None)["action"], "create")
        body = analysis.render(findings, additions, CATALOG, DAY, MAPPING, for_issue=True)
        self.assertEqual(analysis.previous_keys(body), analysis.fingerprint(findings))
        same = analysis.decide(findings, {"number": 5, "body": body})
        self.assertEqual(same, {"action": "edit", "added": [], "resolved": []})
        # A day later the same findings: still no comment.
        later, _ = self.all_findings(dt.date(2026, 12, 2))
        self.assertEqual(analysis.decide(later, {"number": 5, "body": body})["action"], "edit")
        # A finding resolved: a comment.
        fewer = [f for f in findings if f.key != "gone:gemini:gemini-gone"]
        changed = analysis.decide(fewer, {"number": 5, "body": body})
        self.assertEqual(changed["action"], "comment")
        self.assertEqual(changed["resolved"], ["gone:gemini:gemini-gone"])
        comment = analysis.render_comment(changed, fewer, "https://example.org/run")
        self.assertIn("gone:gemini:gemini-gone", comment)
        # Nothing left: closed; nothing and no issue: nothing done.
        quiet = [f for f in findings if f.level == analysis.INFO]
        self.assertEqual(analysis.decide(quiet, {"number": 5, "body": body})["action"], "close")
        self.assertEqual(analysis.decide(quiet, None)["action"], "none")

    def test_an_issue_without_the_marker_counts_as_all_new(self):
        findings, _ = self.all_findings()
        decision = analysis.decide(findings, {"number": 5, "body": "written by hand"})
        self.assertEqual(decision["action"], "comment")
        self.assertEqual(decision["added"], analysis.fingerprint(findings))

    def test_summary_and_issue(self):
        findings, additions = self.all_findings()
        summary = analysis.render(findings, additions, CATALOG, DAY, MAPPING, "https://x/run")
        issue = analysis.render(findings, additions, CATALOG, DAY, MAPPING, for_issue=True)
        self.assertIn("Every price compared", summary)
        self.assertNotIn("Every price compared", issue)
        self.assertIn("revision 7", summary)
        self.assertIn("https://example.org/gemini-pricing", issue)
        self.assertIn("**due**: 2026-12-01 (today)", issue)
        # The block to paste is JSON.
        block = re.search(r"```json\n(.*?)\n```", summary, re.S).group(1)
        self.assertEqual(json.loads(block), additions)
        self.assertTrue(issue.rstrip().endswith("-->"))

    def test_nothing_to_report(self):
        quiet = analysis.check_prices(
            CATALOG, {"openrouter": None, "litellm": None}, MAPPING, KNOWN, dt.date(2026, 11, 1)
        )
        text = analysis.render(quiet, {}, CATALOG, dt.date(2026, 11, 1), MAPPING)
        self.assertIn("Nothing to look at", text)


class Fetch(unittest.TestCase):
    KEY = "AIzaTESTKEYtestkey0123456789abcdef"

    def recorder(self, pages):
        calls = []

        def get_json(url, headers):
            calls.append((url, headers))
            return pages.pop(0)

        return calls, get_json

    def test_gemini_pages_with_the_key_in_a_header_only(self):
        calls, get_json = self.recorder(
            [load("gemini_models_page1.json"), load("gemini_models_page2.json")]
        )
        result = watch.fetch_list("gemini", self.KEY, get_json)
        self.assertEqual(result["status"], "ok")
        self.assertEqual(len(result["models"]), 7)
        self.assertEqual(len(calls), 2)
        self.assertIn("pageToken=Cg5tb2RlbHMvZ2VtaW5p", calls[1][0])
        for url, headers in calls:
            self.assertNotIn(self.KEY, url)
            self.assertNotIn("key=", url)
            self.assertEqual(headers, {"x-goog-api-key": self.KEY})

    def test_anthropic_follows_has_more(self):
        first = {"data": [{"id": "claude-a"}], "has_more": True, "last_id": "claude-a"}
        second = {"data": [{"id": "claude-b"}], "has_more": False, "last_id": "claude-b"}
        calls, get_json = self.recorder([first, second])
        result = watch.fetch_list("anthropic", "sk-ant-test-0123456789", get_json)
        self.assertEqual([m["id"] for m in result["models"]], ["claude-a", "claude-b"])
        self.assertIn("after_id=claude-a", calls[1][0])
        self.assertEqual(calls[0][1]["anthropic-version"], watch.ANTHROPIC_VERSION)
        self.assertEqual(calls[0][1]["x-api-key"], "sk-ant-test-0123456789")

    def test_openai_and_mistral_use_a_bearer_header(self):
        for provider, fixture in (
            ("openai", "openai_models.json"),
            ("mistral", "mistral_models.json"),
        ):
            calls, get_json = self.recorder([load(fixture)])
            watch.fetch_list(provider, "sk-test-0123456789", get_json)
            self.assertEqual(calls[0][1], {"Authorization": "Bearer sk-test-0123456789"})
            self.assertNotIn("sk-test", calls[0][0])

    def test_no_key_and_errors_never_carry_the_key(self):
        self.assertEqual(watch.fetch_list("openai", "  ")["status"], "no-key")

        def failing(url, headers):
            raise watch.FetchError(f"HTTP 401 for {headers['x-goog-api-key']}")

        result = watch.fetch_list("gemini", self.KEY, failing)
        self.assertEqual(result["status"], "error")
        self.assertNotIn(self.KEY, json.dumps(result))
        self.assertEqual(watch.redact("x sk-abcdefghijklmnop y", []), "x [key] y")
        self.assertEqual(watch.redact("AIza" + "b" * 35, []), "[key]")

    def test_the_anthropic_version_is_the_apps(self):
        source = (ROOT / "crates" / "providers" / "src" / "anthropic.rs").read_text(
            encoding="utf-8"
        )
        match = re.search(r'const API_VERSION: &str = "([^"]+)"', source)
        self.assertIsNotNone(match)
        self.assertEqual(watch.ANTHROPIC_VERSION, match.group(1))


class CommittedFiles(unittest.TestCase):
    """known.json and mapping.json as committed, against today's catalogue."""

    catalog = json.loads((ROOT / "crates" / "catalog" / "catalog.json").read_text(encoding="utf-8"))
    known = json.loads((HERE / "known.json").read_text(encoding="utf-8"))
    mapping = json.loads((HERE / "mapping.json").read_text(encoding="utf-8"))

    def test_known_json(self):
        self.assertEqual(set(self.known["providers"]), set(analysis.CLOUD))
        for provider, entry in self.known["providers"].items():
            seeded = entry.get("seeded_on")
            if seeded is not None:
                dt.date.fromisoformat(seeded)
            for pattern in entry.get("patterns", []):
                re.compile(pattern["pattern"])
                self.assertTrue(pattern.get("why"), pattern)
            for model_id, why in entry.get("ids", {}).items():
                self.assertTrue(why and isinstance(why, str), model_id)
                # Declining a model the catalogue lists would be a contradiction.
                self.assertNotIn(model_id, analysis.catalogued_ids(self.catalog, provider))
        for ack in self.known.get("prices", []):
            self.assertIn(ack["source"], analysis.THIRD_PARTY_FIELDS)
            self.assertIn(ack["field"], analysis.PRICE_FIELDS)
            self.assertTrue(ack.get("why"))
        valid_sources = set(analysis.THIRD_PARTY_FIELDS) | {
            name.lower() for name in analysis.PROVIDER_NAMES.values()
        }
        all_ids = set()
        for provider in analysis.CLOUD:
            all_ids |= set(analysis.catalogued_ids(self.catalog, provider))
        for ack in self.known.get("retirements", []):
            self.assertIn(ack["model"], all_ids)
            self.assertIn(str(ack["source"]).lower(), valid_sources)
            dt.date.fromisoformat(ack["date"])
            self.assertTrue(ack.get("why"))

    def test_mapping_json_names_catalogue_models(self):
        ids = set()
        for provider in analysis.CLOUD:
            ids |= set(analysis.catalogued_ids(self.catalog, provider))
        for source in ("openrouter", "litellm"):
            for model_id, entry in self.mapping.get(source, {}).items():
                self.assertIn(model_id, ids, f"{source}: {model_id}")
                self.assertIn("id", entry)
                if entry["id"] is None:
                    self.assertTrue(entry.get("why"), model_id)
        for pages in ("pricing_pages", "deprecation_pages"):
            self.assertEqual(set(self.mapping[pages]), set(analysis.CLOUD))
            for url in self.mapping[pages].values():
                self.assertTrue(url.startswith("https://"), url)

    def test_the_report_runs_on_the_committed_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            prices = Path(tmp) / "prices"
            prices.mkdir()
            (prices / "openrouter.json").write_text(
                json.dumps(load("openrouter_models.json")), encoding="utf-8"
            )
            code = watch.main(
                ["report", "--prices", str(prices), "--today", "2026-12-01", "--out", tmp]
            )
            self.assertEqual(code, 0)
            result = json.loads((Path(tmp) / "result.json").read_text(encoding="utf-8"))
            self.assertIn(result["action"], ("create", "none"))
            for name in ("summary.md", "issue.md", "comment.md", "known-additions.json"):
                self.assertTrue((Path(tmp) / name).exists(), name)


if __name__ == "__main__":
    unittest.main()
