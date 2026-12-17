# Lab: A cue changes what becomes available

This is a graph exercise inspired by Anderson's ACT*, not a reproduction of its activation equations. Think of a repair panel, its latch, and its gasket. A panel cue can lead to either part; a latch cue can lead onward to the gasket but not back to the panel. Edges are directed. A score follows a path at half strength per hop, rounded down; competing paths take the maximum, not a sum. Keeping the previous score allows walks up to the round limit. No cue creates new strength.

From the repository root:

```sh
python3 labs/cue_spread.py
python3 labs/cue_spread.py --test
rustc --edition=2021 -D warnings labs/cue_spread.rs -o /tmp/cue_spread
/tmp/cue_spread
/tmp/cue_spread --test
```

The panel cue gives scores 48, 24, 24; the route through the latch gives only 12 to the gasket and does not add to its 24. The latch cue gives 0, 48, 24. Try removing the direct panel-to-gasket edge: in the first trace the gasket now reaches 12, and it needs a second round to do so. Both tests compare the relaxation to direct walk enumeration over all 512 three-node directed graphs (including self-edges), four seed patterns, and four depths. These integer scores are not calibrated psychological measurements.
