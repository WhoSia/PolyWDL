"""Fit core for calibrate_wdl_tau: KL grid, adaptive k, model-only concentration."""

import math

from eval_rows import load_evals
from wdl_data import candidates, load_masters, material_of
from calibrate_errors import CalibrationError
from calibrate_model import model_only  # noqa: F401
from calibrate_sigma import slope_sigma, sigma_lookup  # noqa: F401
from wdl_model import distribution

TAUS_LINEAR = [1, 2, 3, 4, 5, 6, 8, 10]
TAUS_LOGIT = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0]
BETAS = [0.0, 0.25, 0.5, 0.75, 1.0]
EPSS = [1e-9, 1e-3, 1e-2, 5e-2]
K_GRID = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0]
T_ELO_PER_TAU = 0.0625  # tau = 0.0625 * T_Elo  =>  T_Elo = 16 * tau


def kl(target, dist):
    return sum(t * math.log(t / max(p, 1e-300)) for t, p in zip(target, dist) if t > 0)


def build_records(eval_path, masters_path):
    """(cps, material, target, top_index) per FEN with a Masters distribution (first block only)."""
    table = load_masters(masters_path)
    out, seen, eval_fens = [], set(), set()
    for fen4, board, block in load_evals(eval_path):
        eval_fens.add(fen4)
        if fen4 in seen:
            continue
        seen.add(fen4)
        games = table.get(fen4)
        cands = candidates(block, board)
        if not games or len(cands) < 2:
            continue
        freqs = [games.get(uci, 0) for uci, _ in cands]
        total = sum(freqs)
        if total == 0:
            continue
        top = freqs.index(max(freqs)) if max(freqs) > 0 else None
        out.append(([cp for _, cp in cands], material_of(board), [f / total for f in freqs], top))
    if not out:
        raise CalibrationError(
            f"0 positions have >=2 eval candidates and a Masters distribution "
            f"(eval FENs {len(eval_fens)}, Masters FENs {len(table)}); "
            "the first four FEN fields must match between the two files")
    return out


def score_setting(records, space, tau, beta=0.0, eps=1e-9, adaptive_k=None, sigma=None):
    total_kl, hits = 0.0, 0
    for cps, material, target, top in records:
        t = tau if adaptive_k is None else adaptive_k * sigma(material)
        dist = distribution(cps, material, t, space, freqs=target, beta=beta, eps=eps)
        total_kl += kl(target, dist)
        hits += dist.index(max(dist)) == top
    n = len(records)
    return total_kl / n, hits / n


def fit(records):
    """Best (tau, beta, eps) per score space by mean KL, and the adaptive k."""
    if not records:
        raise CalibrationError("no records to fit")
    best = {}
    for space, taus in (("linear", TAUS_LINEAR), ("logit", TAUS_LOGIT)):
        scored = [(score_setting(records, space, tau, beta, eps) + (tau, beta, eps))
                  for tau in taus for beta in BETAS for eps in EPSS]
        kl_v, acc, tau, beta, eps = min(scored, key=lambda r: r[0])
        best[space] = {"tau": tau, "beta": beta, "eps": eps, "kl": kl_v, "top1": acc}
    return best


def fit_adaptive(records, sigma_fn):
    if not records:
        raise CalibrationError("no records to fit")
    scored = [(score_setting(records, "linear", None, 0.0, 1e-9, adaptive_k=k, sigma=sigma_fn), k)
              for k in K_GRID]
    (kl_v, acc), k = min(scored, key=lambda r: r[0][0])
    return {"k": k, "kl": kl_v, "top1": acc}
