Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Invoke-GitGrep {
  param(
    [string]$Pattern,
    [string[]]$Paths
  )

  & git grep -n $Pattern -- @Paths | Out-Null
  if ($LASTEXITCODE -ne 0) {
    throw "Expected GENES policy text was not found for pattern: $Pattern"
  }
}

function Assert-RegistryMetadata {
  param([string]$Path)

  $registry = Get-Content -Raw $Path | ConvertFrom-Json
  foreach ($fletch in $registry.fletches) {
    if ($fletch.metadata.owner_repo -ne "GENES") {
      throw "Registry row $($fletch.id) is missing GENES owner_repo."
    }
    if ($fletch.metadata.fetch_policy -ne "local_file") {
      throw "Registry row $($fletch.id) is missing local_file fetch_policy."
    }
    if ($fletch.metadata.custody_status -ne "repo_owned") {
      throw "Registry row $($fletch.id) is missing repo_owned custody_status."
    }
    if ([string]::IsNullOrWhiteSpace($fletch.metadata.validation_state)) {
      throw "Registry row $($fletch.id) is missing validation_state."
    }
    if ($fletch.metadata.authority_boundary -ne "not real-world genealogy or kinship certification") {
      throw "Registry row $($fletch.id) is missing kinship authority boundary."
    }
    if ($fletch.metadata.adoption_boundary -ne "does not approve downstream consumer adoption") {
      throw "Registry row $($fletch.id) is missing downstream adoption boundary."
    }
  }
}

$BoundaryManifest = Get-Content "docs\pitfall-boundaries.v1.json" -Raw | ConvertFrom-Json
if ($BoundaryManifest.schema -ne "genes.pitfall-boundaries.v1") {
  throw "Unexpected GENES boundary schema: $($BoundaryManifest.schema)"
}
if ($BoundaryManifest.owner_repo -ne "GENES") {
  throw "Unexpected GENES boundary owner: $($BoundaryManifest.owner_repo)"
}
if ($BoundaryManifest.authority.adjudication -ne "owning downstream repositories or domain authorities") {
  throw "GENES must not own adjudication"
}
if ($BoundaryManifest.authority.consumer_adoption -ne "owning downstream repositories") {
  throw "GENES must not own consumer adoption"
}

function Get-Boundary {
  param([string]$PitfallId)

  $Boundary = @($BoundaryManifest.boundaries | Where-Object { $_.pitfall_id -eq $PitfallId })
  if ($Boundary.Count -ne 1) {
    throw "Expected one boundary for $PitfallId, found $($Boundary.Count)"
  }
  $Boundary[0]
}

$KinshipBoundary = Get-Boundary "GENES-PF-01"
if ($KinshipBoundary.boundary -ne "biological_tree_not_universal_kinship") {
  throw "GENES-PF-01 must keep biological trees separate from universal kinship"
}
if (-not (@($KinshipBoundary.first_class_relationship_forms) -contains "ritual kinship")) {
  throw "GENES-PF-01 must keep ritual kinship first-class"
}
if (-not (@($KinshipBoundary.blocked_claims) -contains "non-biological kinship can be reduced to notes")) {
  throw "GENES-PF-01 must block demoting non-biological kinship to notes"
}

$SuccessionBoundary = Get-Boundary "GENES-PF-02"
if ($SuccessionBoundary.boundary -ne "succession_claim_not_adjudication") {
  throw "GENES-PF-02 must keep succession claims separate from adjudication"
}
if (-not (@($SuccessionBoundary.owned_elsewhere) -contains "game outcome")) {
  throw "GENES-PF-02 must route game outcomes to consumers"
}
if (-not (@($SuccessionBoundary.blocked_claims) -contains "recognized claim is a legal ruling")) {
  throw "GENES-PF-02 must block recognized claims as legal rulings"
}

$ConsumerBoundary = Get-Boundary "GENES-PF-03"
if ($ConsumerBoundary.boundary -ne "consumer_fixture_not_adoption_contract") {
  throw "GENES-PF-03 must keep consumer fixtures separate from adoption contracts"
}
if (-not (@($ConsumerBoundary.not_adoption_contract_without) -contains "consumer-owned acceptance matrix")) {
  throw "GENES-PF-03 must require consumer-owned acceptance matrix"
}
if (-not (@($ConsumerBoundary.blocked_claims) -contains "passing fixture proves downstream adoption")) {
  throw "GENES-PF-03 must block passing fixture as downstream adoption"
}

# Checks GENES-PF-01: biological descent must not erase other kinship systems.
Invoke-GitGrep "adoption\|fosterage\|affinity\|contested parentage" @(
  "README.md",
  "QUALITY_RUBRIC.md",
  "docs/community-lineage-expansion.md",
  "fixtures/seed-genes.json"
)

# Checks GENES-PF-02: succession claim status must not become adjudication.
Invoke-GitGrep "does not decide real-world legal inheritance\|claim status\|contested" @(
  "README.md",
  "QUALITY_RUBRIC.md",
  ".roles"
)

# Checks GENES-PF-03: consumer fixtures must not imply adopted contracts.
Invoke-GitGrep "does not force downstream repos\|Consumers own\|downstream boundary" @(
  "README.md",
  "PRODUCT_PLAN.md",
  ".roles"
)

# Checks GENES-PF-04: registry rows must preserve owner/custody/fetch posture,
# validation state, authority boundary, and downstream adoption boundary.
Assert-RegistryMetadata ".fletch/registries/genes-foundation-assets.json"
