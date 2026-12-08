# PORTO proof-depth validation

PORTO's existing source-custody schema requires every record to declare
`source_status` and explain it with `custody_note`. The validator checks that
contract for the current provisional Ash Vale corpus without defining a
route-cost formula. It rejects non-provisional statuses until a later validator
can verify their required `source_refs`.

```powershell
.\scripts\validate-provisional-custody.ps1
.\scripts\validate-provisional-custody.ps1 -Path fixtures\proof-depth\invalid-routes.md
```

The Ash Vale corpus returns `valid: true`. The intentionally incomplete fixture
exits 1 with `missing-custody-note` and `unsupported-source-status` findings.
