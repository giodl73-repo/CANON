param(
  [string[]]$Path
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
if (-not $Path) {
  $Path = @(
    "regions\ash-vale\places.md",
    "regions\ash-vale\routes.md",
    "regions\ash-vale\access-profiles.md"
  )
}

$findings = [Collections.Generic.List[object]]::new()
$recordCount = 0

function Test-MeaningfulScalar([AllowNull()][string]$Value) {
  if ([string]::IsNullOrWhiteSpace($Value)) {
    return $false
  }
  $normalized = $Value.Trim()
  if (
    $normalized.Length -ge 2 -and (
      ($normalized.StartsWith("'") -and $normalized.EndsWith("'")) -or
      ($normalized.StartsWith('"') -and $normalized.EndsWith('"'))
    )
  ) {
    $normalized = $normalized.Substring(1, $normalized.Length - 2).Trim()
  }
  -not [string]::IsNullOrWhiteSpace($normalized) -and
    $normalized -notin @("|", ">", "|-", ">-", "|+", ">+")
}

function Get-TopLevelFields([string]$Yaml) {
  $fields = @{}
  $lines = $Yaml -split '\r?\n'
  for ($index = 0; $index -lt $lines.Count; $index++) {
    if ($lines[$index] -notmatch '^([a-z][a-z0-9_]*):[ \t]*(.*)$') {
      continue
    }
    $key = $Matches[1]
    $value = $Matches[2].Trim()
    if ($value -match '^[|>][+-]?$') {
      $body = [Collections.Generic.List[string]]::new()
      for ($bodyIndex = $index + 1; $bodyIndex -lt $lines.Count; $bodyIndex++) {
        if ($lines[$bodyIndex] -match '^[a-z][a-z0-9_]*:') {
          break
        }
        if ($lines[$bodyIndex].Trim()) {
          $body.Add($lines[$bodyIndex].Trim())
        }
        $index = $bodyIndex
      }
      $value = ($body -join " ").Trim()
    }
    $fields[$key] = $value
  }
  $fields
}

foreach ($inputPath in $Path) {
  $resolvedPath = if ([IO.Path]::IsPathRooted($inputPath)) {
    $inputPath
  } else {
    Join-Path $repoRoot $inputPath
  }
  if (-not (Test-Path -LiteralPath $resolvedPath -PathType Leaf)) {
    $findings.Add([ordered]@{
      code = "missing-input"
      path = $inputPath
      recordId = $null
      message = "validation input does not exist"
    })
    continue
  }

  $text = Get-Content -LiteralPath $resolvedPath -Raw
  $blocks = [regex]::Matches($text, '(?ms)```yaml\s*\r?\n(.*?)\r?\n```')
  if ($blocks.Count -eq 0) {
    $findings.Add([ordered]@{
      code = "no-records"
      path = $inputPath
      recordId = $null
      message = "input contains no fenced YAML records"
    })
    continue
  }

  $seenIds = @{}
  foreach ($block in $blocks) {
    $recordCount++
    $fields = Get-TopLevelFields $block.Groups[1].Value
    $idField = @("access_profile_id", "route_id", "place_id") |
      Where-Object { $fields.ContainsKey($_) } |
      Select-Object -First 1
    $recordId = if ($idField) { $fields[$idField] } else { $null }

    if (-not $recordId) {
      $findings.Add([ordered]@{
        code = "missing-record-id"
        path = $inputPath
        recordId = $null
        message = "record has no place_id, route_id, or access_profile_id"
      })
    } elseif ($seenIds.ContainsKey($recordId)) {
      $findings.Add([ordered]@{
        code = "duplicate-record-id"
        path = $inputPath
        recordId = $recordId
        message = "record id appears more than once in this input"
      })
    } else {
      $seenIds[$recordId] = $true
    }

    $sourceStatus = $fields["source_status"]
    if (-not (Test-MeaningfulScalar $sourceStatus)) {
      $findings.Add([ordered]@{
        code = "missing-source-status"
        path = $inputPath
        recordId = $recordId
        message = "record does not declare source_status"
      })
    } elseif ($sourceStatus -ne "provisional") {
      $findings.Add([ordered]@{
        code = "unsupported-source-status"
        path = $inputPath
        recordId = $recordId
        message = "this proof validator accepts only provisional records"
      })
    }
    if (-not (Test-MeaningfulScalar $fields["custody_note"])) {
      $findings.Add([ordered]@{
        code = "missing-custody-note"
        path = $inputPath
        recordId = $recordId
        message = "record does not explain its source custody"
      })
    }
  }
}

$report = [ordered]@{
  schema = "porto.provisional-custody-validation.v1"
  valid = $findings.Count -eq 0
  recordCount = $recordCount
  findingCount = $findings.Count
  findings = @($findings)
}
$report | ConvertTo-Json -Depth 6
if (-not $report.valid) {
  exit 1
}
