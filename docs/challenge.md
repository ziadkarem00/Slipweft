# Independent wording challenge

The [48 synthetic tickets](../examples/routing/challenge.csv) were committed before scoring the unchanged Windows v1.1.0 release. Each uses a different scenario, with no shared family names or exact subjects from the pilot or first holdout. The author knew the routing vocabulary. This is a harder synthetic check, not an external validation corpus or a forecast of customer outcomes.

Run from the checkout with the extracted release and Python 3.10+.

```powershell
python evaluate_desktop.py .\slipweft.exe --challenge
```

The evaluator starts the desktop server, posts CSV, checks the queue choices before corrections, forces the first ticket back to manual review and checks that CSV, JSON and Markdown omit original subjects and the test email. The existing release thresholds remain specific to the original datasets.

Precision is correct automatic routes divided by all automatic routes. Coverage is automatic routes divided by all tickets. Review recall is deferred cases divided by all tickets labeled for a human. Each language has seven single-destination tickets and five requiring review. Arabic is Egyptian Arabic. Switch combines languages in one ticket.

| Group | Auto-route precision | Coverage | Review cases caught |
| --- | --- | --- | --- |
| All | 22/28 (78.57%) | 28/48 (58.33%) | 14/20 (70.00%) |
| ar | 6/7 (85.71%) | 7/12 (58.33%) | 4/5 (80.00%) |
| arabizi | 5/6 (83.33%) | 6/12 (50.00%) | 4/5 (80.00%) |
| en | 5/7 (71.43%) | 7/12 (58.33%) | 3/5 (60.00%) |
| switch | 6/8 (75.00%) | 8/12 (66.67%) | 3/5 (60.00%) |
| high | 8/11 (72.73%) | 11/16 (68.75%) | 3/6 (50.00%) |
| low | 5/7 (71.43%) | 7/16 (43.75%) | 5/7 (71.43%) |
| normal | 9/10 (90.00%) | 10/16 (62.50%) | 6/7 (85.71%) |

Incorrect automatic route: en screen_reader => access

Incorrect automatic route: en voided_sale => billing

Incorrect automatic route: ar former_driver => delivery

Incorrect automatic route: arabizi prior_credit => billing

Incorrect automatic route: switch promo_translate => billing

Incorrect automatic route: switch size_and_cost => billing

Six automatic suggestions needed a person. A screen-reader complaint mentioned login, for example, and a translation complaint quoted payment. Three of six high-priority review cases were caught. Inspect high-priority suggestions against the source first. Keep subjects hidden on shared screens and use the queue selector to return uncertain tickets to review. This test changes no rules or release thresholds.
