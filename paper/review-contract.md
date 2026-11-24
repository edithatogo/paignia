# Paignia JOSS review contract

Edition 01 · 25 November 2026 · Author review

## Question and scope

Can a Rust application use the qualified Paignia 0.1.0 static profile to solve a fully observed finite game and replay its policy and utilities from a versioned, ontology-linked record? The computational quantities are the selected actions and expected player payoffs in the public synthetic buyer–seller example, and the count of classes and properties with a validated witness in the pinned UOGTO edition. There is no statistical population or causal estimand. The two application cases supply previously qualified use evidence. Keep higher-dimensional Nash feasibility in its existing research track.

- Software candidate `a04a19da06cc50e310a172574ed66f62000b891a`. [Pinned source](https://github.com/edithatogo/paignia/tree/a04a19da06cc50e310a172574ed66f62000b891a)
- Ontology snapshot `cc0c84201929996580bb4af98774cf2145b224ae`. [Pinned ontology and licence](https://github.com/edithatogo/UOGTO/tree/cc0c84201929996580bb4af98774cf2145b224ae)
- Source and evidence inventory as of this edition. Main paper and bibliography are `paper.md` and `paper.bib`. The companion frozen package contains the candidate snapshot and archive evidence, locked inputs and runtime, replay instructions, and declared output manifest. This edition uses no workbook, supplement or graphical abstract. No co-author feedback has been supplied.

## Claims and acceptance criteria

| Material claim and paper location | Authoritative evidence and scope | Disposition if evidence fails |
| --- | --- | --- |
| The static profile admits a finite fully observed graph, solves decision and chance continuations, and records policy and payoff identities. Summary, Software design. | `docs/architecture/game-runtime-contract-v1.md`, `docs/architecture/game-result-contract-v1.md`, `crates/paignia-io/README.md` and the source at the candidate revision. Admission and tie semantics apply to that profile. | Narrow to behaviors evidenced by the pinned contract and implementation. |
| Lottery and take are selected, with buyer 2 and seller 4. The three wire/RDF artifacts match the reference and 12 negative controls reject. Research impact, first paragraph. | `verification/uogto_interchange/game.ttl` and `expected-policy.json`. Expected vector is (0.25(8,-2)+0.75(0,6)). The seller's 6 exceeds 3 and the buyer's 2 exceeds 1. Use `verify.py`, the output hash list and the control receipt. | Any unexplained mismatch blocks the affected claim. Retain expected and observed results and the failing control. |
| The pinned UOGTO revision has a witness for 322 classes and 212 properties in 35 fixtures. Research impact, second paragraph. | `ontology-lock.json`, `coverage.py`, and the class, property and fixture rows in the replayed term coverage JSON. Each witness is a graph/shape result within the locked edition. The README documents the `hasTransactionCost` domain mapping for this pin. | Recompute exact counts from the locked graph. Withdraw full witness coverage if any declaration fails. Disclose any nondeterminism affecting the comparison. |
| The two application cases ran against the same attested archives. Research impact, final paragraph. | Reimbursement `8e7b0674b234521e97abd7e65b655892fb646636` (six passed) and Innovate `7999fddec28fea30e93c67c4e15857c42c884616` (five passed). These are application-owned integration receipts and calculation oracles. [Qualification record](https://github.com/edithatogo/paignia/blob/e675da1a3a8bf9fbf88c43d25171643965aa05e7/docs/validation/receipts/t20-candidate/README.md) | Drop the affected use claim if archive or case identity cannot be verified. Treat the applications as evidence from the development ecosystem. |

No subgroup or statistical sensitivity analysis applies. Qualification depends on the admitted game profile, exact candidate and ontology lock, and the preserved tests above.

## JOSS review and submission conditions

- The draft follows the sections and Markdown source format for a JOSS software paper. Review the compiled sections, citations, word count and article metadata using Inara. [Paper format](https://joss.readthedocs.io/en/latest/paper.html)
- Review software statement of need, scholarly effort, documentation, licensing, installation/testing, community guidelines, availability and research evidence using the official criteria. The candidate package and its qualification establish the tested software identity. Author and affiliation sign-off, acknowledgements, conflicts, full AI-tool/version disclosure and human review remain pending. [JOSS reviewer criteria](https://joss.readthedocs.io/en/latest/review_criteria.html)
- JOSS currently requires more than six months of active public repository history. Paignia was created publicly in November 2026. Document the public history of the transferred implementation for an editor to assess and verify current eligibility at submission. The provider's signed release and independently verified archival DOI are still pending. [Submission criteria](https://joss.readthedocs.io/en/latest/submitting.html) · [Original source transfer](https://github.com/edithatogo/paignia/pull/2)
- The container panel supplies an internal computational execution receipt for this edition. Scientific, software-domain and reporting review of the exact draft, any written objections, and final author approval remain open. Reviewers should record name, role, date, edition hash, objections and disposition. Successful reproducibility supports the computational statements. A change to the stated scope or candidate requires review of the affected claims.

The current distribution is for review within the project. Journal submission, a public community CODECHECK and publication require a later author decision.
