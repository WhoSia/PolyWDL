import json
import os
import sys
import urllib.parse

import chess
import chess.polyglot
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import fetch_lichess_masters_cache as fc  # noqa: E402
import seed_opening_candidates as seed  # noqa: E402

FIXTURE = os.path.join(os.path.dirname(HERE), "tests", "fixtures", "lichess_masters_response.json")


def fixture_body():
    with open(FIXTURE, "rb") as f:
        data = json.load(f)
    data.pop("_provenance")
    return json.dumps(data).encode("utf-8")


class FakeExplorer:
    """Answers explorer queries; records every request.

    table: FEN -> explorer JSON. legal=N: otherwise answer with the first N legal
    moves of the queried position, 100 games each (a realistic answer, so every
    child is a legal move of its parent).
    """

    def __init__(self, table=None, default_moves=None, legal=None):
        self.table = table or {}
        self.default_moves = default_moves
        self.legal = legal
        self.urls = []
        self.script = []  # optional list of statuses/headers to return first

    def __call__(self, url):
        self.urls.append(url)
        if self.script:
            return self.script.pop(0)
        fen = urllib.parse.parse_qs(urllib.parse.urlparse(url).query)["fen"][0]
        if fen in self.table:
            return 200, json.dumps(self.table[fen]).encode(), {}
        if self.legal is not None:
            board = chess.Board(fen)
            picks = sorted(board.legal_moves, key=lambda m: m.uci())[: self.legal]
            body = moves_json(*[(m.uci(), 100) for m in picks])
            return 200, json.dumps(body).encode(), {}
        if self.default_moves is not None:
            return 200, json.dumps(self.default_moves).encode(), {}
        return 404, b"", {}


def moves_json(*entries):
    out = []
    for uci, games in entries:
        out.append({"uci": uci, "white": games, "draws": 0, "black": 0})
    total = sum(g for _, g in entries)
    return {"white": total, "draws": 0, "black": 0, "moves": out}


def run(tmp_path, fetch, **kw):
    out = tmp_path / "masters_cache.jsonl"
    argv = ["--out", str(out), "--delay", "0"]
    for k, v in kw.items():
        text = ",".join(v) if isinstance(v, list) else str(v)
        argv += [f"--{k.replace('_', '-')}", text]
    args = fc.parse_args(argv)
    sleeps = []
    logs = []
    stats = fc.crawl(args, fetch, sleeps.append, logs.append)
    return out, stats, sleeps, logs


def start_fen():
    return " ".join(chess.Board().fen().split()[:4]) + " 0 1"


def test_fixture_parses_with_the_documented_fields():
    parsed = fc.parse_response(fixture_body())
    white, draws, black, moves = parsed
    assert (white, draws, black) == (1200000, 500000, 800000)
    assert [m["uci"] for m in moves] == ["e2e4", "d2d4", "g1f3", "h2h4"]


def test_query_url_carries_a_full_fen_and_no_game_lists():
    url = fc.query_url(fc.ENDPOINTS["masters"], "masters", chess.Board())
    q = urllib.parse.parse_qs(urllib.parse.urlparse(url).query)
    assert q["fen"] == [start_fen()]
    assert q["topGames"] == ["0"] and q["recentGames"] == ["0"]
    assert "speeds" not in q


def test_lichess_source_adds_speed_and_rating_filters():
    url = fc.query_url(fc.ENDPOINTS["lichess"], "lichess", chess.Board())
    q = urllib.parse.parse_qs(urllib.parse.urlparse(url).query)
    assert q["speeds"] == ["blitz,rapid,classical"]


def test_fresh_crawl_writes_one_record_per_position(tmp_path):
    fake = FakeExplorer(legal=2)
    out, stats, sleeps, _ = run(tmp_path, fake, max_ply=2, min_games=1)
    keys = [json.loads(l)["key"] for l in out.read_text().splitlines()]
    assert len(keys) == len(set(keys))
    assert stats["written"] == len(keys) == stats["requested"]


def test_resume_does_not_request_cached_positions(tmp_path):
    fake = FakeExplorer(legal=2)
    out, first, _, _ = run(tmp_path, fake, max_ply=2, min_games=1)
    fake2 = FakeExplorer(legal=2)
    _, second, _, _ = run(tmp_path, fake2, max_ply=2, min_games=1)
    assert second["requested"] == 0
    assert second["cached"] > 0
    assert fake2.urls == []


def test_damaged_last_line_is_skipped_and_the_crawl_continues(tmp_path):
    out = tmp_path / "masters_cache.jsonl"
    out.write_text('{"key":"0000000000000001","fen":"x","moves":[]}\n{"key":"ab')
    fake = FakeExplorer(legal=2)
    _, stats, _, _ = run(tmp_path, fake, max_ply=1, min_games=1)
    assert stats["requested"] >= 1
    loaded = fc.load_cache(str(out))
    assert 1 in loaded  # the intact record is kept


def test_429_honours_retry_after_then_succeeds(tmp_path):
    fake = FakeExplorer(legal=2)
    fake.script = [(429, b"", {"Retry-After": "7"})]
    _, stats, sleeps, logs = run(tmp_path, fake, max_ply=0, roots=[])
    assert stats["written"] == 1 and stats["failed"] == 0
    assert 7.0 in sleeps
    assert any("HTTP 429" in m for m in logs)


def test_persistent_404_is_counted_and_not_cached(tmp_path):
    fake = FakeExplorer()  # every query is 404
    out, stats, _, _ = run(tmp_path, fake, max_ply=0, roots=[])
    assert stats["failed"] == 1 and stats["written"] == 0
    assert not out.exists() or out.read_text() == ""


def test_network_errors_back_off_and_give_up(tmp_path):
    fake = FakeExplorer()
    fake.script = [(0, b"", {})] * 10
    _, stats, sleeps, _ = run(tmp_path, fake, max_ply=0, max_retries=3, roots=[])
    assert stats["failed"] == 1
    backoff = [x for x in sleeps if x > 0]  # zero entries are the pre-request delay
    assert backoff == [2.0, 4.0, 8.0]  # exponential, one wait per retry


def test_request_budget_stops_the_crawl(tmp_path):
    fake = FakeExplorer(legal=2)
    _, stats, _, logs = run(tmp_path, fake, max_ply=4, min_games=1, max_requests=3)
    assert stats["requested"] == 3
    assert any("budget" in m for m in logs)


def test_an_illegal_child_move_is_skipped_not_fatal(tmp_path):
    table = {start_fen(): moves_json(("e7e5", 100), ("e2e4", 100))}  # e7e5 is illegal for white
    fake = FakeExplorer(table=table, legal=2)
    _, stats, _, _ = run(tmp_path, fake, max_ply=1, min_games=1, roots=[])
    assert stats["illegal"] == 1
    assert stats["written"] >= 2


def test_min_games_prunes_children(tmp_path):
    table = {start_fen(): moves_json(("e2e4", 100), ("h2h4", 3))}
    fake = FakeExplorer(table=table)
    _, _, _, _ = run(tmp_path, fake, max_ply=3, min_games=50, roots=[])
    queried = [urllib.parse.parse_qs(urllib.parse.urlparse(u).query)["fen"][0] for u in fake.urls]
    assert queried[0] == start_fen()
    h4 = chess.Board()
    h4.push_uci("h2h4")
    assert " ".join(h4.fen().split()[:4]) + " 0 1" not in queried


def test_max_ply_bounds_the_walk(tmp_path):
    fake = FakeExplorer(legal=2)
    out, _, _, _ = run(tmp_path, fake, max_ply=1, min_games=1, roots=[])
    plies = [chess.Board(json.loads(l)["fen"] + " 0 1").fullmove_number for l in out.read_text().splitlines()]
    assert len(plies) == 1 + 2  # start, then its two replies; nothing beyond ply 1


def test_output_is_readable_by_the_candidate_seeder(tmp_path):
    fake = FakeExplorer(table={start_fen(): moves_json(("e2e4", 100))})
    out, _, _, _ = run(tmp_path, fake, max_ply=0, min_games=1, roots=[])
    freq = seed.load_freq(str(out))
    assert freq[chess.polyglot.zobrist_hash(chess.Board())] == {"e2e4": 100}


def test_bad_root_move_is_rejected(tmp_path):
    with pytest.raises(SystemExit):
        run(tmp_path, FakeExplorer(), roots=["Ke9"])
