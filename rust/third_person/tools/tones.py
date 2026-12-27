"""How the baked pictures of things have to change so that a thing is as bright and as colorful as its sprite.

The light that is baked into a picture makes it paler. The factors for red, green and blue come from a comparison of model and
sprite in the game, at the same place in the same light. What has a fire or a lamp is left out: that light is meant to be seen.
"""

import numpy as np

TONES = {
    "CLIP": (0.85, 0.80, 0.72), "AMMO": (0.43, 0.65, 0.36), "SBOX": (0.78, 0.81, 0.85), "BROK": (0.84, 0.83, 0.80), "SHEL": (1.10, 0.90, 0.60), "ROCK": (0.94, 0.96, 0.82),
    "CELL": (0.65, 0.63, 0.62), "CELP": (0.42, 0.40, 0.38), "BPAK": (0.77, 0.70, 0.52), "STIM": (0.95, 0.95, 0.94),
    "MEDI": (0.80, 0.80, 0.80), "BON1": (0.31, 0.31, 0.61), "BON2": (0.72, 0.73, 0.72), "ARM1": (0.84, 1.21, 0.79),
    "ARM2": (0.45, 0.45, 1.10),
    "CAND": (1.40, 1.40, 1.40), "CBRA": (1.12, 1.00, 0.62),
    "SHOT": (1.05, 0.95, 0.75), "MGUN": (0.58, 0.56, 0.55), "LAUN": (0.74, 0.76, 0.77), "PLAS": (0.75, 0.72, 0.74),
    "CSAW": (0.66, 0.60, 0.48), "BFUG": (0.74, 0.73, 0.73), "SOUL": (0.90, 0.90, 1.00), "PINV": (1.00, 0.80, 0.70),
    "PSTR": (0.68, 0.65, 0.65), "PINS": (0.87, 0.31, 0.65), "SUIT": (1.21, 1.23, 1.23), "PVIS": (0.90, 0.85, 0.90),
    "COL1": (1.20, 1.25, 1.09), "COL2": (1.15, 1.22, 1.06), "COL3": (1.25, 0.52, 0.52), "COL4": (1.25, 0.47, 0.50),
    "COL5": (1.14, 1.18, 1.00), "COL6": (1.20, 0.90, 0.90), "FSKU": (0.86, 0.88, 0.66), "TRE1": (1.17, 1.15, 1.05),
    "TRE2": (1.02, 0.98, 0.87), "SMIT": (0.93, 0.93, 0.83), "POL1": (1.21, 1.13, 1.12), "POL2": (1.50, 1.18, 1.12),
    "POL3": (1.04, 0.89, 0.84), "POL4": (1.03, 1.15, 0.96), "POL5": (0.95, 0.44, 0.41), "POL6": (1.22, 1.24, 1.21),
    "GOR1": (1.25, 1.12, 1.00), "GOR2": (1.42, 1.16, 1.00), "GOR3": (1.05, 0.90, 0.80), "GOR4": (1.45, 1.24, 1.06),
    "GOR5": (1.30, 1.18, 1.05), "BSKU": (0.41, 0.36, 1.13), "YSKU": (1.20, 1.03, 0.95), "RSKU": (1.21, 0.55, 0.58),
}


def toned(sprite, picture):
    """The picture of a thing, RGBA in bytes, in the colors of its sprite."""
    factors = np.array(TONES.get(sprite, (1.0, 1.0, 1.0)) + (1.0,))
    return np.clip(np.round(picture * factors), 0, 255).astype(np.uint8)
