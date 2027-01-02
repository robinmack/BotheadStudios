#!/usr/bin/env python3
"""Writes how the grass clump's blades stand, from a measured sward (docs/46 row 118).

Source: Shibayama, M. (2001). Estimation of leaf area and leaf inclination
distributions of perennial ryegrass, tall fescue, and white clover canopies using an
electromagnetic 3-D digitizer. Grassland Science 47(3): 303-306.
DOI 10.14941/grass.47.303. A perennial ryegrass stand digitised leaf by leaf, each leaf
as four flat lengths: leaf area index 2.1; leaf width 0.32-0.34 cm; Fig. 2 gives the
share of leaf area in each 5-degree class of leaf inclination.

READ OFF A CHART: the shares below are Fig. 2's ryegrass bars as read by eye, about one
point of share either way a class; they sum to 95.4 as read and are used as shares of
their own sum. The paper prints no table of them.

What is taken from the measurement: the leaf area index (the clump's `stand`), and the
inclination of each quarter of each blade (its `bend_deg`).
DECLARED, not measured: which blade gets which angles (the angles are the distribution's
own 128 even quantiles; the steepest 32 are the blades' lowest quarters, the next 32
the second, and so on, so every blade is steepest at its foot); which way a blade bends
(outward from the clump's middle); where the blades root (unchanged); the blade itself
(`grass-blade`: its length 0.35 m and width 3.03 mm are that assembly's own, and its
width is under the paper's 3.2-3.4 mm).

Run from the engine's root, then `cargo run -p engine --bin compile-assemblies`.
"""
import json, math

# Inclination from the level, degrees: the class's lower edge, and its share as read.
CLASSES = [(0, 1.5), (5, 1.2), (10, 1.8), (15, 2.0), (20, 1.2), (25, 1.7), (30, 2.8),
           (35, 3.0), (40, 3.2), (45, 4.7), (50, 5.7), (55, 7.0), (60, 8.2), (65, 10.3),
           (70, 11.5), (75, 14.5), (80, 10.3), (85, 4.3)]
LEAF_AREA_INDEX = 2.1
QUARTERS = 4
SOURCE = ("Shibayama 2001, Grassland Science 47(3): 303-306, DOI 10.14941/grass.47.303 "
          "(perennial ryegrass, leaf area index 2.1; inclinations read off Fig. 2)")


def quantile(q):
    """The inclination below which a share `q` of the leaf area lies (even within a class)."""
    total = sum(s for _, s in CLASSES)
    run = 0.0
    for low, share in CLASSES:
        if run + share >= q * total:
            return low + 5.0 * (q * total - run) / share
        run += share
    return 90.0


def main():
    path = "assets/assemblies/grass-tuft.json"
    tuft = json.load(open(path))
    blades = tuft["contains"]
    n = len(blades)
    # Steepest first.
    angles = sorted((quantile((k + 0.5) / (QUARTERS * n)) for k in range(QUARTERS * n)),
                    reverse=True)
    for i, blade in enumerate(blades):
        at = blade["arrangement"]["at_m"]
        # Each quarter takes its own blade order through its 32 angles, so that the
        # blade steepest at its foot is not also the steepest everywhere.
        bend = [round(90.0 - angles[j * n + (i * (2 * j + 1)) % n], 3) for j in range(QUARTERS)]
        blade["arrangement"] = {
            "kind": "at",
            "at_m": at,
            "along": [0.0, 1.0, 0.0],
            "bend_deg": bend,
            "turn_deg": round(-math.degrees(math.atan2(at[2], at[0])), 3),
        }
    tuft["stand"] = {"leaf_area_index": LEAF_AREA_INDEX, "source": SOURCE}
    mark = "\n\nHOW THE BLADES STAND (2026-12-27)."
    tuft["notes"] = tuft["notes"].split(mark)[0] + mark + (
        " Each blade stands in four equal lengths at the inclinations a measured perennial"
        " ryegrass stand has (" + SOURCE + "); the clump stands for its own leaf area over"
        " that stand's leaf area index of ground, not for its outline. The earlier leaf"
        " area index of 3.0 and the splay were not from a measurement and are gone; the"
        " blade's own length and width, and where the blades root, are still declared."
        " See scripts/make_grass_tuft.py for what was read and how.")
    json.dump(tuft, open(path, "w"), indent=2)
    open(path, "a").write("\n")
    mean_cos = sum(math.cos(math.radians(a)) for a in angles) / len(angles)
    print(f"{n} blades; mean cosine of inclination {mean_cos:.3f}")


main()
