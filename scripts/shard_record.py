"""Turn one analysis into a `polywdl.eval_shard.v1` pinned_sf record."""

from uci_records import board_for, deepest_lines

import grid_common as grid


def evaluate_task(engine, task, shard_id, params, identity, limit):
    row = {**task, "multipv": params["multipv"], "min_depth": params["depth"]}
    board = board_for(row)
    depth, infos = deepest_lines(engine, board, row, limit)
    pvs = []
    for info in infos:
        if "wdl" not in info:
            raise ValueError("engine sent no WDL (UCI_ShowWDL)")
        score = info["score"].white()
        kind = {"mate": score.mate()} if score.is_mate() else {"cp": score.score()}
        wdl = info["wdl"].white()
        pvs.append({"move": info["pv"][0].uci(), **kind,
                    "eval_wdl": [wdl.wins, wdl.draws, wdl.losses]})
    return {
        "schema": "polywdl.eval_shard.v1", "shard_id": shard_id,
        "key": task["key"], "fen": task["fen"], "source": "pinned_sf", **identity,
        "depth": depth, "multipv": params["multipv"],
        "nodes": max(info.get("nodes", 0) for info in infos), "pvs": pvs,
        "timestamp": grid.now().isoformat(timespec="seconds"),
    }
