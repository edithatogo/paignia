---
title: "Paignia for reproducible finite-game computation in Rust"
tags:
  - Rust
  - game theory
  - backward induction
  - research software
  - semantic interoperability
authors:
  - name: Dylan A Mordaunt
    orcid: 0000-0002-9775-0603
    affiliation: "1, 2, 3"
affiliations:
  - name: The University of Melbourne, Melbourne, Australia
    index: 1
  - name: Flinders University, Adelaide, Australia
    index: 2
  - name: Victoria University of Wellington, Wellington, New Zealand
    index: 3
date: 25 November 2026
bibliography: paper.bib
---

# Summary

Paignia is an open-source Rust library for representing and solving finite games. This paper examines the static, fully observed game profile of the signed and archived version 0.1.0 [@paignia]. A researcher can describe a sequential decision problem with identified players, actions, chance events and terminal payoffs, then obtain a contingent policy and expected payoff for each player. The optional interchange package connects the Rust computation to the Universal Open Game Theory Ontology (UOGTO) [@uogto], preserving source identifiers through the calculation. The accompanying computational record demonstrates this path on a public buyer–seller example and separately measures which terms from a fixed ontology revision have a validated example.

# Statement of need

Paignia grew out of the [New Drug Reimbursement Game](https://github.com/edithatogo/new-drug-reimbursement-game), a research software project inspired by Brita A. K. Pekarsky's analysis of the negotiation between a manufacturer and a publicly funded health system [@pekarsky; @reimbursement]. The manufacturer and funder have different objectives. A larger payment can raise the manufacturer's return and leave the funder with fewer resources for care elsewhere. The reimbursement model supplies the offer menu, assumptions about innovation and the opportunity cost of spending, and the utility calculations. The shared library grew from the need to examine the possible responses under those assumptions and to replay the selected policy as the model changed.

A sequential model used in applied research often has to be reconstructed from several places. The game diagram defines the order of decisions, a table supplies the utilities, and an analysis script chooses the method and encodes the same model again. A reader may be able to match the reported expected payoff while still being unable to tell which action the model selected after an unrealized chance outcome. When the same method is embedded in different applications, differences in model admission or tie handling can also change what investigators report.

Paignia gives applications a common representation and calculation boundary. The calling application supplies the players, assumptions and payoff values. Paignia validates the graph and returns choices associated with their decision states and players. A researcher can inspect the resulting policy, including choices after events that may never occur in one realization, and connect the policy back to the submitted model. The intended users are research software developers who need to call finite-game methods from Rust and retain a machine-readable record of the calculation.

# State of the field

Gambit provides established tools for constructing and analysing finite strategic and extensive-form games, including a command line, a graphical interface and a Python API. Its rational payoff representations and exact solvers are useful for checking suitable small games [@gambit]. OpenSpiel provides procedural game environments, information states and algorithms for research on learning, search and planning through C++ and Python [@openspiel]. It supplies reference implementations for counterfactual regret minimization and exploitability on compatible games [@zinkevich; @openspiel]. These tools support broader game families and methods than the Paignia profile studied here.

The first Paignia callers already shared Rust code for finite decisions. Extracting that code gave them an embedded interface with typed game identities and results, which they could qualify as a dependency against their own cases. A file conversion or an additional Gambit command could have carried the game into an existing solver. The callers would still have needed to specify and test state admission, the link from each input record to each reported choice, and the Rust dependency interface. Paignia's contribution is that combined, testable workflow for a documented subset of standard extensive-form models [@kuhn]. It has separate contracts for methods such as bounded normal-form Nash search and perfect-recall regret minimization [@nash; @zinkevich; @paigniareplay].

# Software design

The core represents a game as a finite directed acyclic graph. Decision nodes identify a controlling player, chance nodes associate outgoing transitions with probabilities, and terminal nodes carry utilities. The static interchange profile requires a fully observed decision at every decision node and complete terminal utilities. Shared continuation nodes can be represented once. Backward induction compares the controlling player's continuation payoffs at a decision, takes a probability-weighted expectation at a chance node and includes the resulting choices across the whole graph in the returned policy. The wire format preserves the declared action order. The solver resolves payoff ties within its tolerance by lexicographic action identity. The result records the method, status and tolerance with the policy and expected utilities.

Native applications can use the model and solver directly. For interchange, the separate package accepts a versioned JavaScript Object Notation (JSON) request. The workflow starts with asserted Resource Description Framework (RDF) records, checks the graph and shapes, and projects the admitted game into that request [@rdf; @shacl; @paigniareplay]. Rust performs the solve. The accompanying tooling maps the result back to RDF with links to the source transitions and payoff records. This separation lets Rust consumers package and test the solver without the RDF tooling or a simulation runtime. UOGTO supplies the game, player and result vocabulary. Paignia adds terms for action order and the association of a terminal state with its payoff profile. JSON-LD can express the RDF graph in JSON syntax [@jsonld]. The Paignia solver request defines its own profile, fields and admission rules.

# Research impact statement

The public example presents the buyer with a choice between a guaranteed buyer payoff of 1 and a lottery. On one lottery branch, with probability 0.25, the buyer and seller receive 8 and −2. On the other branch the seller chooses between receiving 6 and receiving 3. The seller takes 6, leaving the buyer 0 on that branch. The replay selects the lottery and the seller's take action, yielding expected payoffs of **2 for the buyer** and **4 for the seller**. The JSON request, JSON result and RDF result are compared by SHA-256. The same verifier requires 12 malformed inputs or mismatched records to be rejected. These checks test the recorded choices and their provenance alongside the arithmetic. [@paigniareplay]

A second replay checks the vocabulary separately. The 35 fixtures pass graph round-trip and shape checks. They establish contextual instance witnesses for 322 classes and subject–value witnesses for 212 properties under the locked UOGTO revision. The report selects those witnesses from 33 of the checked fixtures. The term census measures interchange with this edition of the ontology. The numerical evidence in this paper comes from the finite-game replay above. [@paigniareplay; @uogto]

The same attested core and solver archives were used in two application-owned test cases. The reimbursement model used the finite offer menu in Pekarsky's Chapter 8 and checked the selected offer, firm rent and net health benefit against its independent calculation. Innovate replayed a sequential pricing commitment against its own demand and payoff calculation. Both cases ran with the provider checkout absent [@reimbursement; @paigniaqualification]. The public synthetic example and the term witnesses form the computational package for this draft. A broader evaluation will first compare policy and utility accuracy on equivalent games, then measure time and memory at matched accuracy and test each downstream model with its own oracle. The present evidence establishes scoped use and reproducibility.

# Acknowledgements

The initial Rust implementation was transferred from the New Drug Reimbursement Game project. The review copy leaves funding and contributor acknowledgements for author confirmation.

# References
