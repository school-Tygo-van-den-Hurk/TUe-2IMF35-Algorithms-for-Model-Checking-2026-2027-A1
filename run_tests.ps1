param(
    [switch]$IncludeBenchmarks
)

$ErrorActionPreference = "Stop"

Write-Host "=== Running Cargo unit & integration tests ==="
cargo test

Write-Host "`n=== Running Part 1 testcase suites (Naive & Emerson-Lei) ==="
cargo build --release --example collect_excel_data
$exe = ".\target\release\examples\collect_excel_data.exe"

foreach ($suite in @("boolean", "combined", "fixpoints_only", "modal_operators")) {
    Write-Host "--- $suite ---"
    & $exe $suite
}

if ($IncludeBenchmarks) {
    Write-Host "`n=== Running Part 2 benchmarks (dining, german, boardgame) ==="
    foreach ($bench in @("dining", "german", "boardgame")) {
        Write-Host "--- $bench ---"
        & $exe $bench
    }
}
