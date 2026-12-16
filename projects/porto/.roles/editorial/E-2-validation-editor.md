---
name: validation-editor
slug: validation-editor
tier: editorial
version: "1.0"
role: editorial
scope: local
applies_to: [product-plan, schema, seed-region, route-report, evidence-packet]
domain_signals: [validation, acceptance, test, check, smoke, invariant, deterministic]
collaborates_with: [P-5-source-custodian]
---

# E-2 - Validation Editor

## Key question

Can the artifact be checked with repeatable commands or concrete acceptance
criteria?

## What this role checks

- Every pulse names validation commands or acceptance checks.
- Region, route, access, and evidence-packet artifacts have a
  `QUALITY_RUBRIC.md` score before promotion.
- Route-cost and evidence-packet claims become deterministic once code exists.
- Documentation-only pulses still have reviewable completeness criteria.

