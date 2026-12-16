# Compare · v0.2.1

Select two entries by file order. A is the baseline. Positive change means B is larger, which can be undesirable for costs or latency. Percentages use the absolute baseline. N/A indicates an undefined result. Bookmarks last until the workspace resets.

    tokenscope-cli --compare examples/plan.json 1 2
    tokenscope-cli --compare examples/plan.json 1 2 1 100

The optional final pair sets a ceiling on B. Invalid or missing metrics and exceeded ceilings exit unsuccessfully. CSV uses full file order for IDs. Run cargo test --locked compare::checks to reproduce the numbered checks. The values below are for entry A of the small fixture embedded in src/compare.rs.

30 days, USD. Break-even hit rates beyond 0–100 indicate a boundary outside attainable cache shares. Caps clamp negative room to zero. Replay adds the first turn as uncached context. Batch assumes no cache and half price.

| ID | Capability | Expected A |
|---:|---|---:|
| 1 | Effective prompt USD per M | 3 |
| 2 | Blended USD per M | 4 |
| 3 | Prompt share % | 50 |
| 4 | Cache share of prompt bill % | 33.333333333333 |
| 5 | Output to prompt cost ratio | 1 |
| 6 | Cost per output M incl prompt | 12 |
| 7 | Monthly cached tokens M | 15 |
| 8 | Monthly uncached tokens M | 15 |
| 9 | Monthly output tokens M | 15 |
| 10 | Output spend parity tokens per call | 500 |
| 11 | Days until budget runs out | 45 |
| 12 | Required discount % | 0 |
| 13 | Traffic growth headroom % | 50 |
| 14 | Max output tokens per call | 1000 |
| 15 | Max prompt tokens per call | 2000 |
| 16 | Max output USD per M | 12 |
| 17 | Max blended prompt USD per M | 6 |
| 18 | Budget per request USD | 0.009 |
| 19 | Monthly premium vs cheapest USD | 45 |
| 20 | Break-even cache hit % | -100 |
| 21 | Full cache monthly USD | 150 |
| 22 | Remaining cache opportunity USD | 30 |
| 23 | Cache outage surcharge % | 16.66666666667 |
| 24 | Cost per extra output token USD monthly | 0.18 |
| 25 | Cost per extra prompt token USD monthly | 0.09 |
| 26 | Trim output by 20% USD saved | 18 |
| 27 | Half-price uncached batch USD total | 105 |
| 28 | Retry until success at 10% failure USD | 200 |
| 29 | Two-turn replay USD incl first call | 540 |
| 30 | 10% fallback to cheapest USD | 175.5 |
| 31 | Compare two entries | See assertion |
| 32 | Swap baseline and candidate | See assertion |
| 33 | Multi-word search | See assertion |
| 34 | Exclude multiple keywords | See assertion |
| 35 | Category isolation | See assertion |
| 36 | Differences only | See assertion |
| 37 | Increase detection | See assertion |
| 38 | Decrease detection | See assertion |
| 39 | Undefined input audit | See assertion |
| 40 | Minimum relative change | See assertion |
| 41 | Alphabetic index | See assertion |
| 42 | Rank by absolute relative change | See assertion |
| 43 | Top N report | See assertion |
| 44 | Metric bookmarks | See assertion |
| 45 | Focus on bookmarked measures | See assertion |
| 46 | Reset filters preserving selection | See assertion |
| 47 | CSV report with escaped names | See assertion |
| 48 | Markdown comparison table | See assertion |
| 49 | CLI file comparison | See assertion |
| 50 | CI absolute ceiling by metric number | See assertion |

