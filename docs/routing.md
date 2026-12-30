# Desktop routing evidence · 1.1.0

The desktop uses a hand-built phrase inventory, with no statistical fitting. It lowercases text, normalizes Arabic digits, common letter variants and vowel marks, then compares contiguous whole words against the inventory. A match to exactly one queue produces a suggestion unless a listed uncertainty marker is present. No match, multiple queues or an uncertainty marker mean human review. Overlapping phrases in different queues therefore defer. Priority is validated and preserved independently.

The [inventory](../examples/routing/train.csv) contains eight cue families. A [48-ticket pilot](../examples/routing/pilot.csv) found one missed Arabizi alternative question (“wala”). Before correcting the rule, 26 of 27 automatic routes were correct and 15 of 16 review cases were caught. After the correction the pilot gave 26/26 and 16/16. The pilot is a development regression set.

## Separate synthetic check

The [36 held-out tickets](../examples/routing/heldout.csv) use nine new scenario families after the correction. All translations of a scenario stay together. No family names or full subject templates overlap the development sets. Individual routing words and the three destination categories necessarily recur. These are hand-written cases from the same author, with correlated translations, not an independent estimate of production reliability.

The [evaluator](../evaluate_desktop.py) submits a CSV via the executable's loopback API and compares the JSON export to its review rows. Precision counts correct suggestions among routed tickets. Coverage counts all routed tickets among all inputs. Review recall counts expected review cases that reached review. Each language group contains a mixed request, an unrelated topic and a negated topic. The four groups are Egyptian Arabic (ar), Arabizi, English (en) and code-switching (switch). Results use default queues and no manual changes.

| Group | Auto-route precision | Coverage | Review cases caught |
| --- | --- | --- | --- |
| All | 16/16 (100.00%) | 16/36 (44.44%) | 12/12 (100.00%) |
| ar | 4/4 (100.00%) | 4/9 (44.44%) | 3/3 (100.00%) |
| arabizi | 5/5 (100.00%) | 5/9 (55.56%) | 3/3 (100.00%) |
| en | 4/4 (100.00%) | 4/9 (44.44%) | 3/3 (100.00%) |
| switch | 3/3 (100.00%) | 3/9 (33.33%) | 3/3 (100.00%) |
| high | 5/5 (100.00%) | 5/12 (41.67%) | 4/4 (100.00%) |
| low | 5/5 (100.00%) | 5/12 (41.67%) | 4/4 (100.00%) |
| normal | 6/6 (100.00%) | 6/12 (50.00%) | 4/4 (100.00%) |

All four combined requests, four unrelated topics and four negations went to review. Eight of the 24 tickets with a single intended destination also needed review. Unseen vocabulary, spelling and phrasing matter. For example, a request for a statement may mention neither an invoice nor a payment. A perfect score on just 16 suggestions is weak evidence. Review results before taking action.

## Reproduce

From the checkout, supply the path to the extracted Windows executable or substitute your own build.

```powershell
python evaluate_desktop.py .\extracted\slipweft.exe
python evaluate_desktop.py .\extracted\slipweft.exe --pilot
python evaluate.py .\extracted\slipweft.exe
python tests/desktop.py .\extracted\slipweft.exe
```

The last two checks cover the separate English CLI baseline (7/8 queues, including the missed T05 refund) and desktop smoke tests. The CLI uses its original naïve Bayes provider. The [Edge test](../tests/browser.cjs) drives the embedded interface, including custom rules, preview clearing and all three download formats. Desktop tests launch the actual executable with `--serve` to keep control of the test browser.
