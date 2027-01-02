"""Opening tree from classical lines and ECO rows, with per-position eval lookup.

A node is a position reached by one move. Lines sharing a prefix share nodes.
Evals come from a Lichess-schema JSONL (cp White POV, deepest block per FEN).
"""


import chess
import chess.polyglot

from tree_eval import key_fen, load_eval_index  # noqa: F401
from wdl_data import material_of

RESULTS = ("1-0", "0-1", "1/2-1/2", "*")
HEADERS = ("pgn", "line", "moves", "focus")  # column titles of the TSV files


def sans_of(text):
    """SAN tokens of a move text, without move numbers, `...` marks and results."""
    return [t for t in text.replace(".", " ").split() if not t.isdigit() and t not in RESULTS]


def read_rows(path, column):
    """[(label, sans)] from a TSV: label is column 0 (family or ECO code), moves in `column`."""
    rows = []
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            if not line.strip() or line.startswith("#"):
                continue
            cols = line.rstrip("\n").split("\t")
            if len(cols) > column and cols[column] not in HEADERS:
                rows.append((cols[0], sans_of(cols[column])))
    return rows


class Node:
    def __init__(self, board, path, san, evals):
        self.board = board
        self.path = path  # SAN tuple from the start position
        self.san = san
        self.ply = len(path)
        self.fen4 = key_fen(board)
        self.key = chess.polyglot.zobrist_hash(board)
        self.material = material_of(board)
        self.eval = evals.get(self.fen4)  # (cp_white, depth) or None: unexplored
        self.children = {}

    def pgn(self):
        return pgn_text(self.path)


def pgn_text(sans):
    """'1. e4 c5 2. Nf3' from a SAN sequence."""
    out = []
    for i, san in enumerate(sans):
        out.append(f"{i // 2 + 1}. {san}" if i % 2 == 0 else san)
    return " ".join(out)


def add_line(root, sans, evals):
    """Insert one line below `root`, creating only the missing nodes."""
    node, board = root, root.board.copy(stack=False)
    for san in sans:
        board.push(board.parse_san(san))
        if san not in node.children:
            node.children[san] = Node(board.copy(stack=False), node.path + (san,), san, evals)
        node = node.children[san]
    return node


def start_node(evals):
    return Node(chess.Board(), (), None, evals)


def walk(node):
    """Every node below `node`, depth first, parents before children."""
    for san in node.children:
        yield node.children[san]
        yield from walk(node.children[san])


def find_fen(root, fen4):
    """First node (depth first) whose first four FEN fields equal `fen4`, or None."""
    if root.fen4 == fen4:
        return root
    for n in walk(root):
        if n.fen4 == fen4:
            return n
    return None


def find_pgn(root, text):
    """Node reached by following the SAN tokens of `text`, or None if the line is not in the tree."""
    node = root
    for san in sans_of(text):
        node = node.children.get(san)
        if node is None:
            return None
    return node
