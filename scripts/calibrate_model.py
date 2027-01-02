"""Model-only comparison: top-move concentration per score space and tau (no Masters data)."""

from calibrate_errors import CalibrationError
from eval_rows import load_evals
from wdl_data import candidates, material_of
from wdl_model import distribution

TAUS_LINEAR = [1, 2, 3, 4, 5, 6, 8, 10]
TAUS_LOGIT = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0]


def model_only(eval_path, limit=None):
    """Concentration of the top move per space at each tau, without Masters data."""
    rows = []
    for i, (_, board, block) in enumerate(load_evals(eval_path)):
        if limit and i >= limit:
            break
        cands = candidates(block, board)
        if len(cands) >= 2:
            rows.append(([cp for _, cp in cands], material_of(board)))
    if not rows:
        raise CalibrationError("0 eval positions with >=2 candidates (check the eval schema)")
    table = {}
    for space, taus in (("linear", TAUS_LINEAR), ("logit", TAUS_LOGIT)):
        for tau in taus:
            tops = [max(distribution(c, m, tau, space)) for c, m in rows]
            table[f"{space}:{tau}"] = {"mean_top1": sum(tops) / len(tops),
                                       "share_ge_0_9": sum(t >= 0.9 for t in tops) / len(tops)}
    return {"positions": len(rows), "table": table}
