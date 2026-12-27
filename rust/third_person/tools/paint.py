"""Smooth random patterns, for tools that paint."""

import numpy as np


def noise(p, scale, seed, octaves=4):
    """Smooth and random, about 0 to 1."""
    total, much = 0, 0
    for octave in range(octaves):
        q = p * np.array(scale, np.float32) * 2**octave + 100
        cell = np.floor(q).astype(int)
        t = q - cell
        t = t * t * (3 - 2 * t)
        x, y, z = (np.stack([cell, cell + 1]) % 64).transpose(2, 0, 1)
        value = np.random.default_rng(seed + octave).random((64, 64, 64), np.float32)
        plane = [[value[x[a], y[b], z[0]] * (1 - t[:, 2]) + value[x[a], y[b], z[1]] * t[:, 2] for b in (0, 1)] for a in (0, 1)]
        line = [b[0] * (1 - t[:, 1]) + b[1] * t[:, 1] for b in plane]
        total = total + (line[0] * (1 - t[:, 0]) + line[1] * t[:, 0]) / 2**octave
        much += 1 / 2**octave
    return total / much


def step(value, low, high):
    t = np.clip((value - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)
