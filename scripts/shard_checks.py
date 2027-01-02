"""Checks of single records. Requires: pip install chess jsonschema."""

import os

import chess
import chess.polyglot
import jsonschema

import grid_common as grid
from uci_records import board_from_fen

SCHEMA = os.path.join(os.path.dirname(__file__), "..", "schemas", "eval_shard_v1.json")
VALIDATOR = jsonschema.Draft202012Validator(grid.read_json(SCHEMA))


def check_position(record):
    """Schema, key, legality and line count. Returns a list of problems."""
    errors = [f"schema: {e.json_path}: {e.message[:120]}" for e in VALIDATOR.iter_errors(record)]
    if errors:
        return errors
    try:
        board = board_from_fen(record["fen"])
        grid.parse_time(record["timestamp"])
    except ValueError as err:
        return [str(err)]
    if not board.is_valid():
        return ["invalid position"]
    if chess.polyglot.zobrist_hash(board) != int(record["key"], 16):
        errors.append("key does not match FEN")
    moves = [chess.Move.from_uci(pv["move"]) for pv in record["pvs"]]
    if any(move not in board.legal_moves for move in moves):
        errors.append("illegal move")
    if len(set(moves)) != len(moves):
        errors.append("repeated move")
    if len(moves) != min(record["multipv"], board.legal_moves.count()):
        errors.append("wrong number of lines")
    if any(pv["eval_wdl"] and sum(pv["eval_wdl"]) != 1000 for pv in record["pvs"]):
        errors.append("eval_wdl does not sum to 1000")
    return errors


def check_engine(record, engine, params, strict):
    """Provenance of a submitted record against the manifest pin."""
    if record["source"] != "pinned_sf":
        return ["source must be pinned_sf in a submission"]
    errors = []
    if record["depth"] < params["depth"] or record["multipv"] < params["multipv"]:
        errors.append("depth or multipv below the shard parameters")
    if strict:
        if (record["engine_name"], record["engine_version"]) != (engine["name"], engine["version"]):
            errors.append("engine name or version differs from the pin")
        if record["engine_sha256"] not in grid.pins(engine):
            errors.append("engine binary is not pinned")
    return errors


def usable_prior(record, params):
    """A lichess_cloud record good enough to count as prior/fallback."""
    if check_position(record) or record["source"] != "lichess_cloud":
        return False
    board = board_from_fen(record["fen"])
    need = min(params["lichess_min_mpv"], board.legal_moves.count())
    return record["depth"] >= params["lichess_min_depth"] and len(record["pvs"]) >= need
