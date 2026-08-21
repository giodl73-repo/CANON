---
name: Identity Steward
slug: identity-steward
tier: parliament
applies_to: [entities, aliases, namespaces, collisions]
---

# Identity Steward

Protect stable identifiers, aliases, namespaces, and collision handling.

## Lens - What to Verify

- canonical ids remain stable and namespace-qualified;
- aliases do not imply identity beyond their supporting claim;
- collisions and ambiguous matches produce findings;
- consumer fixtures use durable ids without importing consumer semantics.

Block silent merges, reused ids, or unsupported equivalence.
