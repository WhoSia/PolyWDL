"""Stockfish WDL model and the two softmax spaces (mirrors src/wdl.rs).

u_linear = 100 * (W + D/2)            utility in points, the production space
u_logit  = logit(W + D/2)             log-odds of the expected score, in nats
p_i ∝ exp((u_i - u_max) / tau) * (f_i + eps)^beta   (optional popularity prior)
"""

import math

SF19 = ([-142.72052667, 372.35176398, -340.71073572, 415.23490212],
        [5.93832785, 15.61267078, -30.57816876, 69.63866711])
SF171 = ([-13.50030198, 40.92780883, -36.82753545, 386.83004070],
         [96.53354896, -165.79058388, 90.89679019, 49.29561889])
MODELS = {"sf19": SF19, "sf171": SF171}


def ab(model, material):
    """Coefficients (a, b) for a total material count, clamped to 17..78."""
    (a3, a2, a1, a0), (b3, b2, b1, b0) = MODELS[model]
    m = min(max(material, 17), 78) / 58.0
    a = ((a3 * m + a2) * m + a1) * m + a0
    b = ((b3 * m + b2) * m + b1) * m + b0
    return a, b


def score(cp, material, model="sf19"):
    """Expected score W + D/2 in [0, 1] for a side-to-move centipawn value."""
    a, b = ab(model, material)
    v = cp * a / 100.0
    w = 1.0 / (1.0 + math.exp((a - v) / b))
    l = 1.0 / (1.0 + math.exp((a + v) / b))
    d = max(0.0, 1.0 - w - l)
    return w + 0.5 * d


def u_linear(cp, material, model="sf19"):
    return 100.0 * score(cp, material, model)


def u_logit(cp, material, model="sf19"):
    s = min(max(score(cp, material, model), 1e-9), 1.0 - 1e-9)
    return math.log(s / (1.0 - s))


def softmax(utils, tau, freqs=None, beta=0.0, eps=1e-9):
    """Normalised distribution over candidates with utilities `utils`."""
    top = max(utils)
    raw = [math.exp((u - top) / tau) for u in utils]
    if beta > 0.0 and freqs is not None:
        raw = [r * (f + eps) ** beta for r, f in zip(raw, freqs)]
    total = sum(raw)
    return [r / total for r in raw]


def distribution(cps, material, tau, space="linear", model="sf19", freqs=None, beta=0.0, eps=1e-9):
    util = u_linear if space == "linear" else u_logit
    return softmax([util(cp, material, model) for cp in cps], tau, freqs, beta, eps)
