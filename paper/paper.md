---
title: "Paignia for reproducible finite-game computation in Rust"
tags:
  - Rust
  - game theory
  - backward induction
  - research software
  - semantic interoperability
authors:
  - name: "Author details pending"
    affiliation: 1
affiliations:
  - name: "Affiliation pending author confirmation"
    index: 1
date: 25 November 2026
bibliography: paper.bib
---

# Summary

Paignia is an open-source Rust library for representing and solving finite games. This paper examines the static, fully observed game profile of the verified 0.1.0 candidate [@paignia]. A researcher can describe a sequential decision problem with identified players, actions, chance events and terminal payoffs, then obtain a contingent policy and expected payoff for each player. The optional interchange package connects the Rust computation to the Universal Open Game Theory Ontology (UOGTO) [@uogto], preserving source identifiers through the calculation. The accompanying computational record demonstrates this path on a public buyer–seller example and separately measures which terms from a fixed ontology revision have a validated example.

# Statement of need

A sequential model used in applied research often has to be reconstructed from several places. The game diagram defines the order of decisions, a table supplies the utilities, and an analysis script chooses the method and encodes the same model again. A reader may be able to match the reported expected payoff while still being unable to tell which action the model selected after an unrealized chance outcome. When the same method is embedded in different applications, differences in model admission or tie handling can also change what investigators report.

Paignia gives applications a common representation and calculation boundary. The calling application supplies the players, assumptions and payoff values. Paignia validates the graph and returns choices associated with their decision states and players. A researcher can inspect the resulting policy, including choices after events that may never occur in one realization, and connect the policy back to the submitted model. The intended users are research software developers who need to call finite-game methods from Rust and retain a machine-readable record of the calculation.

# State of the field

Gambit provides established tools for constructing and analysing finite strategic and extensive-form games, including a command line and a Python API [@gambit]. OpenSpiel provides environments and algorithms for work on learning, search and planning in games [@openspiel]. Both are appropriate reference tools when their representations, methods or execution environments fit the research workflow.

The first Paignia callers already shared Rust code for finite decisions. Extracting that code gave them an embedded interface with typed game identities and results, which they could qualify as a dependency against their own cases. A file conversion or an additional Gambit command could have carried the game into an existing solver. The callers would still have needed to specify and test state admission, the link from each input record to each reported choice, and the Rust dependency interface. Paignia's contribution is that combined, testable workflow. The backward-induction algorithm is standard. Gambit and OpenSpiel cover substantially broader families of games than the profile studied here.

# Software design

The core represents a game as a finite directed acyclic graph. Decision nodes identify a controlling player, chance nodes associate outgoing transitions with probabilities, and terminal nodes carry utilities. The static interchange profile requires a fully observed decision at every decision node and complete terminal utilities. Shared continuation nodes can be represented once. Backward induction compares the controlling player's continuation payoffs at a decision, takes a probability-weighted expectation at a chance node and includes the resulting choices across the whole graph in the returned policy. The wire format preserves the declared action order. The solver resolves payoff ties within its tolerance by lexicographic action identity. The result records the method, status and tolerance with the policy and expected utilities.

Native applications can use the model and solver directly. For interchange, the separate package accepts a versioned JavaScript Object Notation (JSON) request. The research workflow starts with asserted Resource Description Framework (RDF) records, checks the restricted graph profile, and projects it into that request. Rust performs the solve. The accompanying tooling maps the result back to RDF with links to the source transitions and payoff records. This separation lets Rust consumers package and test the solver without the RDF tooling or a simulation runtime. It also makes the limits of the projection visible. UOGTO supplies the game, player and result vocabulary. Paignia adds terms for details of this projection, including action order and the association of a terminal state with its payoff profile.

# Research impact statement

The public example presents the buyer with a choice between a guaranteed buyer payoff of 1 and a lottery. On one lottery branch, with probability 0.25, the buyer and seller receive 8 and −2. On the other branch the seller chooses between receiving 6 and receiving 3. The seller takes 6, leaving the buyer 0 on that branch. The replay selects the lottery and the seller's take action, yielding expected payoffs of **2 for the buyer** and **4 for the seller**. The JSON request, JSON result and RDF result are compared by SHA-256. The same verifier requires 12 malformed inputs or mismatched records to be rejected. These checks test the recorded choices and their provenance alongside the arithmetic. [@paignia]

A second replay checks the vocabulary separately. It finds a contextual instance witness for each of 322 classes and a subject–value witness for each of 212 properties across 35 fixtures, under the locked UOGTO revision. The fixtures pass graph round-trip and shape checks. The term census measures interchange with this edition of the ontology. The numerical evidence in this paper comes from the finite-game replay above. [@paignia; @uogto]

The same candidate's attested core and solver archives were used in two application-owned test cases. The reimbursement model replayed its finite offer menu. The Innovate model replayed a sequential pricing commitment. Each ran against its own calculation oracle with the provider checkout absent. These cases show how the static contract has already been used in two applied modelling workflows. The public synthetic example and the term witnesses form the computational package for this draft. [@paigniaqualification]

# AI usage disclosure

OpenAI Codex assisted with Paignia software changes, tests and documentation, and drafted this manuscript and the replay instructions. The draft's technical claims were checked against the pinned source, recorded outputs and application qualification receipts. The final tooling disclosure, human review of AI-assisted material and confirmation of design responsibility are pending author review.

# Acknowledgements

The initial Rust implementation was transferred from the reimbursement modelling project. The review copy leaves funding and contributor acknowledgements for the authors to confirm.

# References
