"""Render the opening tree: a Mermaid `graph TD` and the Markdown page around it."""

from tree_eval import wdl_percent
from tree_model import walk


def _quote(text):
    return text.replace('"', "#quot;")


def _wdl_text(node):
    if node.eval is None:
        return "미탐색 (unexplored)"
    w, d, l = wdl_percent(node.eval[0], node.material)
    return f"W/D/L {w}/{d}/{l}% · d{node.eval[1]}"


def _move_no(node):
    return f"{(node.ply + 1) // 2}{'.' if node.ply % 2 else '...'} {node.san}" if node.san else "시작"


def label(node):
    """Mermaid node label: move, PGN, FEN, Polyglot key, WDL and depth."""
    parts = [f"<b>{_move_no(node)}</b>", f"PGN {node.pgn() or '-'}", f"FEN {node.fen4}",
             f"Polyglot {node.key:016x}", _wdl_text(node)]
    return _quote("<br/>".join(parts))


def mermaid(root, root_label="시작 국면"):
    """graph TD for the subtree at `root`; dotted edges lead to unexplored positions."""
    ids = {id(root): "n0"}
    for node in walk(root):
        ids[id(node)] = f"n{len(ids)}"
    out = ["graph TD", f'  n0["{_quote(root_label)}<br/>{_quote(label(root))}"]']
    for node in walk(root):
        out.append(f'  {ids[id(node)]}["{label(node)}"]')
    for parent in [root, *walk(root)]:
        for child in parent.children.values():
            arrow = "-->" if child.eval is not None else "-.->"
            out.append(f"  {ids[id(parent)]} {arrow}|{_quote(child.san)}| {ids[id(child)]}")
    return "\n".join(out)


def page(title, root, source):
    """Markdown page: a heading, the source note, the diagram, then one row per node."""
    rows = ["| ply | 수 | PGN | FEN | Polyglot key | W/D/L % | depth | 상태 |",
            "|---|---|---|---|---|---|---|---|"]
    for node in walk(root):
        w = d = l = "-"
        depth = "-"
        if node.eval is not None:
            w, d, l = (str(x) for x in wdl_percent(node.eval[0], node.material))
            depth = str(node.eval[1])
        state = "탐색됨" if node.eval is not None else "미탐색"
        rows.append(f"| {node.ply} | {_move_no(node)} | `{node.pgn()}` | `{node.fen4}` | "
                    f"`{node.key:016x}` | {w}/{d}/{l} | {depth} | {state} |")
    return "\n".join([f"# {title}", "", source, "", "```mermaid", mermaid(root), "```", "",
                      *rows, ""])
