$ErrorActionPreference = "Stop"

$Cargo = "cargo"
$KnownCargo = "C:\Users\giodl\.cargo\bin\cargo.exe"
if (Test-Path -LiteralPath $KnownCargo) {
    $Cargo = $KnownCargo
}

function Invoke-FaunaValidate {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Fixture
    )

    $output = & $Cargo run -q -p fauna-cli -- validate $Fixture 2>&1
    return @{
        ExitCode = $LASTEXITCODE
        Output = ($output -join "`n")
    }
}

$valid = Invoke-FaunaValidate "fixtures\proof\proof-depth-fauna.json"
if ($valid.ExitCode -ne 0) {
    Write-Error "Expected proof-depth-fauna.json to validate, got exit $($valid.ExitCode): $($valid.Output)"
}

$invalid = Invoke-FaunaValidate "fixtures\proof\proof-depth-fauna-invalid.json"
if ($invalid.ExitCode -eq 0) {
    Write-Error "Expected proof-depth-fauna-invalid.json to fail duplicate species validation."
}
if ($invalid.Output -notmatch "duplicate_species_id") {
    Write-Error "Expected duplicate_species_id finding in invalid proof output: $($invalid.Output)"
}

Write-Output "PASS accepted proof-depth fixture and rejected duplicate species id fixture"
