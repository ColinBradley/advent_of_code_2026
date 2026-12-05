<#
.SYNOPSIS
Scaffolds a day: src/dayNN.rs from the template below, empty inputs/dayNN.txt and
inputs/dayNN_example.txt for your puzzle input and the puzzle's example, and the
`pub mod dayNN;` line in src/lib.rs.

.EXAMPLE
./new-day.ps1       # today's date
./new-day.ps1 3     # day 3
#>
param(
    [ValidateRange(1, 25)]
    [int]$Day = (Get-Date).Day
)

$ErrorActionPreference = 'Stop'

$nn = '{0:D2}' -f $Day
$srcFile = Join-Path $PSScriptRoot "src/day$nn.rs"
$inputDir = Join-Path $PSScriptRoot 'inputs'
$inputFile = Join-Path $inputDir "day$nn.txt"
$exampleFile = Join-Path $inputDir "day${nn}_example.txt"
$libFile = Join-Path $PSScriptRoot 'src/lib.rs'

if (Test-Path $srcFile) { throw "src/day$nn.rs already exists" }

$template = @'
//! Day __DAY__: https://adventofcode.com/2026/day/__DAY__

pub fn part1(input: &str) -> u64 {
    todo!()
}

pub fn part2(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Your puzzle input, baked into the test binary at compile time.
    const INPUT: &str = include_str!("../inputs/day__NN__.txt");

    /// The example from the puzzle text, baked in the same way.
    const EXAMPLE: &str = include_str!("../inputs/day__NN___example.txt");

    // The real-input tests start with a placeholder answer of 0, so the failure
    // message shows what you got. Once the site accepts it, put it in: the test
    // then guards that answer while you refactor.

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(INPUT), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(INPUT), 0);
    }
}
'@

# [IO.File] writes UTF-8 without a BOM and leaves line endings alone, in any PowerShell version.
$code = $template.Replace('__NN__', $nn).Replace('__DAY__', "$Day")
[IO.File]::WriteAllText($srcFile, $code)

New-Item -ItemType Directory -Force $inputDir | Out-Null
if (-not (Test-Path $inputFile)) { [IO.File]::WriteAllText($inputFile, '') }
if (-not (Test-Path $exampleFile)) { [IO.File]::WriteAllText($exampleFile, '') }

$modLine = "pub mod day$nn;"
if (-not (Select-String -Path $libFile -SimpleMatch $modLine -Quiet)) {
    [IO.File]::AppendAllText($libFile, "$modLine`n")
}

Write-Host "Created src/day$nn.rs, inputs/day$nn.txt and inputs/day${nn}_example.txt (paste your input and the example there)."
