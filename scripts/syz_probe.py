"""Best-move probe: an external UCI engine with SyzygyPath set (called as a process, not linked)."""

import subprocess


def _tb_hits(lines):
    """Largest tbhits value in the engine's info lines (0 when none)."""
    hits = 0
    for line in lines:
        if " tbhits " in line:
            hits = max(hits, int(line.split(" tbhits ")[1].split()[0]))
    return hits


class ProbeError(RuntimeError):
    """The engine gave no tablebase answer for a position."""


class UciProbe:
    def __init__(self, engine_cmd, syzygy_dir, depth=1):
        self.depth = depth
        self.proc = subprocess.Popen(engine_cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL, text=True, bufsize=1)
        self._send("uci")
        self._until("uciok")
        self._send(f"setoption name SyzygyPath value {syzygy_dir}")
        self._send("setoption name Syzygy50MoveRule value true")
        self._send("isready")
        self._until("readyok")

    def _send(self, line):
        self.proc.stdin.write(line + "\n")
        self.proc.stdin.flush()

    def _until(self, token):
        lines = []
        for line in self.proc.stdout:
            lines.append(line.strip())
            if line.startswith(token):
                return lines
        raise ProbeError(f"engine closed before {token!r}")

    def best(self, fen):
        """The engine's root move for `fen`; ProbeError when no tablebase hit was reported."""
        self._send(f"position fen {fen}")
        self._send(f"go depth {self.depth}")
        lines = self._until("bestmove")
        hits = _tb_hits(lines)
        if hits == 0:
            raise ProbeError(f"no tablebase hit for {fen}")
        move = lines[-1].split()[1]
        return None if move in ("(none)", "0000") else move

    def close(self):
        self._send("quit")
        self.proc.wait(timeout=10)
