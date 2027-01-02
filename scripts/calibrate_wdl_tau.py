#!/usr/bin/env python3
"""Calibrate the WDL temperature against Masters moves (fit: KL minimum).

Without --masters: only the model-side comparison (linear vs logit concentration).
With --masters: grid MLE over (tau, beta, eps) per score space, and fixed vs
material-adaptive tau(m) = k * sigma_u(m). sigma_u comes from multi-pass rows
when present, otherwise from a model slope with an assumed cp noise [estimate].
Exit 1 with the reason when the inputs cannot support the calibration.
"""

import argparse
import json
import sys

from calibrate_fit import (T_ELO_PER_TAU, CalibrationError, build_records, fit,
                           fit_adaptive, model_only, sigma_lookup)
from eval_rows import passes_from
from wdl_data import sigma_by_bin


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--eval", required=True, help="eval JSONL (Lichess evals or flat pvs/candidates rows)")
    p.add_argument("--masters", help="masters_cache.jsonl; enables the KL fit")
    p.add_argument("--sigma-cp", type=float, default=10.0, help="assumed cp noise [estimate]")
    p.add_argument("--limit", type=int, default=0, help="model-only: first N positions")
    p.add_argument("-o", "--out", help="JSON report")
    args = p.parse_args(argv)
    try:
        report = {"model_only": model_only(args.eval, args.limit or None)}
        table = sigma_by_bin(passes_from(args.eval))
        report["sigma"] = {
            "source": "multipass_pooled" if table else "model_slope [estimate]",
            "bins": {f"{b}:{d}": {"sigma_u": s, "dof": n} for (b, d), (s, n) in sorted(table.items())},
        }
        if args.masters:
            records = build_records(args.eval, args.masters)
            report["positions"] = len(records)
            report["fit"] = fit(records)
            report["fixed_t_elo"] = {s: r["tau"] / T_ELO_PER_TAU for s, r in report["fit"].items()}
            report["adaptive"] = fit_adaptive(records, sigma_lookup(table, args.sigma_cp))
    except CalibrationError as e:
        print(f"calibrate_wdl_tau: {e}", file=sys.stderr)
        return 1
    text = json.dumps(report, indent=2, sort_keys=True)
    if args.out:
        with open(args.out, "w") as f:
            f.write(text + "\n")
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
