#!/usr/bin/env python3
"""Calibrate the WDL temperature against Masters moves (fit: KL minimum).

Without --masters: only the model-side comparison (linear vs logit concentration).
With --masters: grid MLE over (tau, beta, eps) per score space, and fixed vs
material-adaptive tau(m) = k * sigma_u(m). sigma_u comes from multi-pass rows
when present, otherwise from a model slope with an assumed cp noise [estimate].
"""

import argparse
import json
import math
import sys

from wdl_data import candidates, load_evals, load_masters, material_of, sigma_by_bin
from wdl_model import distribution, u_linear

TAUS_LINEAR = [1, 2, 3, 4, 5, 6, 8, 10]
TAUS_LOGIT = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0]
BETAS = [0.0, 0.25, 0.5, 0.75, 1.0]
EPSS = [1e-9, 1e-3, 1e-2, 5e-2]
K_GRID = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 1.5, 2.0]
T_ELO_PER_TAU = 0.0625  # tau = 0.0625 * T_Elo  =>  T_Elo = 16 * tau


def slope_sigma(material, sigma_cp=10.0):
    """sigma_u(m) = |du/dcp| at cp 0 times assumed cp noise [estimate]."""
    slope = (u_linear(sigma_cp, material) - u_linear(-sigma_cp, material)) / (2 * sigma_cp)
    return abs(slope) * sigma_cp


def kl(target, dist):
    return sum(t * math.log(t / max(p, 1e-300)) for t, p in zip(target, dist) if t > 0)


def build_records(eval_path, masters_path):
    """(cps, material, target, top_index) for positions that have a Masters distribution."""
    table, out = load_masters(masters_path), []
    for fen4, board, block in load_evals(eval_path):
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
    best = {}
    for space, taus in (("linear", TAUS_LINEAR), ("logit", TAUS_LOGIT)):
        scored = [(score_setting(records, space, tau, beta, eps) + (tau, beta, eps))
                  for tau in taus for beta in BETAS for eps in EPSS]
        kl_v, acc, tau, beta, eps = min(scored, key=lambda r: r[0])
        best[space] = {"tau": tau, "beta": beta, "eps": eps, "kl": kl_v, "top1": acc}
    return best


def fit_adaptive(records, sigma_fn):
    scored = [(score_setting(records, "linear", None, 0.0, 1e-9, adaptive_k=k, sigma=sigma_fn), k)
              for k in K_GRID]
    (kl_v, acc), k = min(scored, key=lambda r: r[0][0])
    return {"k": k, "kl": kl_v, "top1": acc}


def model_only(eval_path, limit=None):
    """Concentration of the top move per space at each tau, without Masters data."""
    rows = []
    for i, (_, board, block) in enumerate(load_evals(eval_path)):
        if limit and i >= limit:
            break
        cands = candidates(block, board)
        if len(cands) >= 2:
            rows.append(([cp for _, cp in cands], material_of(board)))
    table = {}
    for space, taus in (("linear", TAUS_LINEAR), ("logit", TAUS_LOGIT)):
        for tau in taus:
            tops = [max(distribution(c, m, tau, space)) for c, m in rows]
            table[f"{space}:{tau}"] = {"mean_top1": sum(tops) / len(tops),
                                       "share_ge_0_9": sum(t >= 0.9 for t in tops) / len(tops)}
    return {"positions": len(rows), "table": table}


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--eval", required=True, help="eval JSONL (Lichess schema, White POV cp)")
    p.add_argument("--masters", help="masters_cache.jsonl; enables the KL fit")
    p.add_argument("--sigma-cp", type=float, default=10.0, help="assumed cp noise [estimate]")
    p.add_argument("--limit", type=int, default=0, help="model-only: first N positions")
    p.add_argument("-o", "--out", help="JSON report")
    args = p.parse_args(argv)
    report = {"model_only": model_only(args.eval, args.limit or None)}
    if args.masters:
        records = build_records(args.eval, args.masters)
        report["positions"] = len(records)
        report["fit"] = fit(records)
        report["fixed_t_elo"] = {s: r["tau"] / T_ELO_PER_TAU for s, r in report["fit"].items()}
        report["adaptive"] = fit_adaptive(records, lambda m: slope_sigma(m, args.sigma_cp))
    text = json.dumps(report, indent=2, sort_keys=True)
    if args.out:
        with open(args.out, "w") as f:
            f.write(text + "\n")
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
