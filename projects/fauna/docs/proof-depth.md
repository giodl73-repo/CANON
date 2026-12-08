# FAUNA proof-depth CLI proof

```powershell
pwsh -NoProfile -File tools\check-fauna-proof.ps1
```

The accepted fixture exits 0 with no error findings. The invalid fixture exits
1 with a `duplicate_species_id` finding.
