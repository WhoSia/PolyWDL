"""sigma_u(m) for the adaptive tau: pooled multi-pass value, else the model slope."""

from wdl_model import u_linear


def slope_sigma(material, sigma_cp=10.0):
    """sigma_u(m) = |du/dcp| at cp 0 times assumed cp noise [estimate]."""
    slope = (u_linear(sigma_cp, material) - u_linear(-sigma_cp, material)) / (2 * sigma_cp)
    return abs(slope) * sigma_cp


def sigma_lookup(table, sigma_cp=10.0):
    """sigma_u(m): pooled multi-pass value of the material bin (largest dof), else the model slope."""
    def sigma(material):
        bin_lo = material // 10 * 10
        best = None
        for (b, _depth), (value, dof) in table.items():
            if b == bin_lo and (best is None or dof > best[1]):
                best = (value, dof)
        return best[0] if best else slope_sigma(material, sigma_cp)
    return sigma
