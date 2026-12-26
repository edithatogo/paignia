# T20 implementation plan

## Phase 1 Repository hardening

- [x] Task: Reconcile alint, RepoHealth, OpenSSF Scorecard and FAIR4RS with their hosted main runs and preserve the score baseline.
- [x] Task: Assess the pinned OpenSSF Security Baseline controls against actual repository, CI and source evidence. Keep individual open controls visible.
- [x] Task: Require up-to-date pull requests and seven checks on the [active main ruleset](https://github.com/edithatogo/paignia/rules/27976609). Preserve the isolated offline scanner and its separate receipts.
- [x] Task: Require signature verification for alint and qualify locked release-mode builds for the public interchange replay and the numerical benchmark.
- [x] Task: Record the hosted scores and resolve remaining verified RepoHealth, alint, Scorecard and [Baseline](../../../docs/validation/security-baseline.md) findings.
- [x] Task: Add bounded coverage-guided fuzzing at input admission and retain deterministic regressions. Run release API checks against an immutable baseline.
- [~] Task: Incorporate the requested immutable Qodana rules through the [supplementary tracked-source profiles](qodana-20261130.md); local execution is complete and exact-head hosted checks remain pending.

The [hosted assessment and release checks](../../../docs/validation/research-software-readiness.md#t20-hosted-baseline) record the starting scores and the two wire and API checks. Release-bound controls remain open pending the signed version and archive.

## Phase 2 Research software and paper

- [x] Task: Link the FAIR4RS evidence to the T19 public reproduction and validate version, installed archives and archive DOI for the selected release. [Distribution verification](../../../docs/validation/receipts/t20-candidate/release-v0.1.0.md)
- [x] Task: Map the [JOSS checklist](../../../docs/validation/paper-reproducibility.md) to repository evidence and qualify Inara using its upstream example.
- [x] Task: Apply Inara to the selected paper draft. Retain exact draft hashes, output and review findings in the private review workspace.
- [x] Task: Document the CODECHECK execution packet with commands, expected values and output hashes.
- [ ] Task: Freeze the draft's computational edition and record independent CODECHECK execution and the resulting certificate.
- [ ] Task: When a maintained R or Python wrapper is admitted, record package installation and behavior against the same provider pin. Apply rOpenSci pkgcheck or pyOpenSci guidance in that wrapper's repository.

## Phase 3 Release qualification

- [x] Task: Requalify both existing application cases against the same candidate archives. Record exact consuming revisions, feature scope, expected results and archive hashes.
- [x] Task: Verify signed version tag, signed or attested archive provenance, installability from archived bytes and DOI resolution before closing the release leaf. [Distribution verification](../../../docs/validation/receipts/t20-candidate/release-v0.1.0.md)

The [0.1.0 candidate record](../../../docs/validation/receipts/t20-candidate/README.md) binds the two replays, the verified archive attestations and the exact main CI and security runs. The [signed release and version archive verification](../../../docs/validation/receipts/t20-candidate/release-v0.1.0.md) confirms that both public channels carry the same qualified bytes.

## Phase 4 Numerical research

- [ ] Task: Develop independent feasibility checks for higher-dimensional jointly weighted payoff hulls. Compare exact feasible sets and cost on representative and degenerate cases before proposing a broader API or research claim.
