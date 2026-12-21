# Paignia JOSS review contract

Edition 02 · 25 November 2026 · Author review

## Scope and research evidence

The paper asks whether a Rust application can use the published Paignia 0.1.0
static profile to solve a fully observed finite game and reproduce its policy
and utilities from an ontology-linked record. Findings concern the public
buyer–seller game, the UOGTO witness census and two previously qualified
application cases. No statistical population, subgroup analysis or causal
estimand applies. Higher-dimensional Nash feasibility remains a separate
research task.

- Software version `0.1.0`, signed tag at `a04a19da06cc50e310a172574ed66f62000b891a`.
  [Release](https://github.com/edithatogo/paignia/releases/tag/v0.1.0) · [Version archive](https://doi.org/10.5281/zenodo.24515285) · [Author metadata](https://api.datacite.org/dois/10.5281/zenodo.24515285)
- UOGTO `cc0c84201929996580bb4af98774cf2145b224ae`. [Pinned vocabulary](https://github.com/edithatogo/UOGTO/tree/cc0c84201929996580bb4af98774cf2145b224ae)
- Main review files are `paper.md` and `paper.bib`. Draft 01 and its original
  internal panel receipt remain hash-bound in the earlier review packet.
  Edition 02 changes the author details, release citation, project background,
  comparison and prospective evaluation text. Its computational sources and
  outputs match the prior packet. Keep this version and its Inara receipt
  together. The paper uses no supplement, workbook or graphical abstract.

## Material claims and limitations

| Claim and location | Source and assessment | Disposition if evidence changes |
| --- | --- | --- |
| Paignia grew from the reimbursement project. Statement of need. | [Incubator](https://github.com/edithatogo/new-drug-reimbursement-game) · [Pekarsky's book](https://doi.org/10.1007/978-3-319-08903-4) · [Paignia source transfer](https://github.com/edithatogo/paignia/pull/2). | Keep authorship and attribution tied to the original source. |
| Static profile validation, choices and expected payoff IDs. Summary and design. | `docs/architecture/game-runtime-contract-v1.md`, `docs/architecture/game-result-contract-v1.md`, and the pinned sources and tests. Tie and admission rules apply to this profile. | Restrict claims to the qualified algorithm and input domain. |
| Lottery and take, payoffs 2 and 4, three reference files, and 12 rejected inputs. Research impact. | `verification/uogto_interchange/{game.ttl,expected-policy.json,verify.py}` at the release commit. Expected vector is 0.25(8, −2) + 0.75(0, 6). Independent replay matched each file and control. | Retain inputs, outputs and failure receipts. Suspend the affected claim for an unexplained mismatch. |
| Witnesses for 322 classes and 212 properties. Research impact. | Pinned `ontology-lock.json` and `coverage.py`. 35 fixtures checked, 33 supplied selected witnesses. The report records the documented `hasTransactionCost` domain mapping. | Recompute and compare exact declaration sets. Restrict ontology and solver claims to their evidenced scope. |
| Both applications used the archived packages. Research impact. | Reimbursement `8e7b0674b234521e97abd7e65b655892fb646636`, six tests. Innovate `7999fddec28fea30e93c67c4e15857c42c884616`, five tests. [Qualification evidence](https://github.com/edithatogo/paignia/blob/e675da1a3a8bf9fbf88c43d25171643965aa05e7/docs/validation/receipts/t20-candidate/README.md) | Drop unmatched application claims. These are scoped use cases from the development ecosystem. |
| Comparative and per-model evaluation. Research impact. | T21 freezes equivalent-game baselines, accuracy measures and runtime measurements before any broad comparison. Application owners qualify substitution against their oracle for each model. | Report completed benchmarks and independent review before adding comparative claims. |

## JOSS eligibility and review scope

Paignia's predecessor repository has substantive public development by
27 July 2026 and an August 2026 research release. The Paignia transfer
documents the upstream source paths and preserved attribution. Paignia's
own public repository dates from 8 November 2026 in Brisbane. The July date
is less than six months before this review. It would reach six calendar
months on 27 January 2027. The standalone timeline reaches six months on
8 May 2027. JOSS asks for more than six months of active public history and
also assesses research use and open development. Its published criteria do
not specify that a split-out repository can inherit predecessor time.
The linked lineage supports a future editorial assessment of continuity.
[July predecessor PR](https://github.com/edithatogo/new-drug-reimbursement-game/pull/12)
· [Predecessor release](https://github.com/edithatogo/new-drug-reimbursement-game/releases/tag/research-only-2026-08-01)
· [Paignia transfer](https://github.com/edithatogo/paignia/pull/2)
· [JOSS submission criteria](https://joss.readthedocs.io/en/latest/submitting.html)

Dylan A Mordaunt's name, ORCID and three affiliations match the archived
release. Funding, conflicts, contribution confirmation and named human
scientific and reporting review of this edition remain open. Record each
reviewer's role, date, edition identity and any objections before submission.
The AI use disclosure is out of the author-review text at the author's
request. Retain the original review record of assistance. A future JOSS
submission requires disclosure with human confirmation under the journal's
current policy. Public CODECHECK certification remains open.

This edition is for author review. The signed software release has its own
DOI and provenance. The manuscript submission decision belongs to the author.
