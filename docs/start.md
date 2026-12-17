# Start here

This is an independent study companion to John R. Anderson’s *The Architecture of Cognition* (Harvard University Press, 1983), focused on ACT*, not the later ACT-R models. Read it alongside the book rather than as a substitute.

## Edition and navigation

The [1983 library scan](https://external.dandelon.com/download/attachments/dandelon/ids/DE004C547B5406CD73B3DC12578B5004A67D9.pdf) verifies the seven chapter starts. The [historical body scan](https://www.scribd.com/document/254926064/Architecture-of-Cognition) supplies the chapter-internal headings, which the printed contents does not enumerate; [publisher reprint preview](https://api.pageplace.de/preview/DT0400.9781317759539_A23902499/preview-9781317759539_A23902499.pdf) cross-checks the structure and first chapter. The guide uses descriptive, original section titles and does not assign original section numbers where the book has none.

## One architecture, several questions

![Working memory exchanges information with declarative and procedural memory](../assets/act-cycle.svg)

Keep representation, availability, control, and learning separate. What information is represented? What is accessible now? Which action fires? Which memory changes persist? A different answer in one box need not imply a different answer in the others.

## Cue spreading lab

Try the **bounded cue walk**. One cue biases a competition over panel, latch and gasket; starting from the latch instead changes the winner even though neither the links nor their weights change. The lab uses integer scores and max pooling to keep the path arithmetic visible. It is not a quantitative implementation of ACT*, and ties are not behavioral predictions.

- [Python implementation](../labs/cue_spread.py)
- [Rust implementation](../labs/cue_spread.rs)
- [How to run the lab](../labs/README.md)
