$ErrorActionPreference = "Stop"

$Cargo = "cargo"
$KnownCargo = "C:\Users\giodl\.cargo\bin\cargo.exe"
if (Test-Path -LiteralPath $KnownCargo) {
    $Cargo = $KnownCargo
}

function Invoke-RiteValidate {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Fixture
    )

    $output = & $Cargo run -q -p rite-cli -- validate $Fixture 2>&1
    return @{
        ExitCode = $LASTEXITCODE
        Output = ($output -join "`n")
    }
}

$valid = Invoke-RiteValidate "fixtures\seed-rite.json"
if ($valid.ExitCode -ne 0) {
    Write-Error "Expected seed-rite.json to validate, got exit $($valid.ExitCode): $($valid.Output)"
}

$invalid = Invoke-RiteValidate "fixtures\fail-duplicate-rite.json"
if ($invalid.ExitCode -eq 0) {
    Write-Error "Expected fail-duplicate-rite.json to fail duplicate rite validation."
}
if ($invalid.Output -notmatch "duplicate_rite_id") {
    Write-Error "Expected duplicate_rite_id finding in invalid proof output: $($invalid.Output)"
}

Write-Output "PASS accepted seed fixture and rejected duplicate rite id fixture"
