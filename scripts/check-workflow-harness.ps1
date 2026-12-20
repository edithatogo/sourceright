[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
# This single reviewed reusable job checks out central source only. Its exact
# source bytes are retained with the adoption record so the timeout policy stays
# offline and bound to the same immutable revision as the caller.
$ReviewedConflictRevision = '3723466f0686592669a08f1d5f0df8f0b5e0cfa0'
$ReviewedConflictCallerSha256 = 'fc35a5ee36eadad6985577be4bb938e6ac91ebe1ee46763aa1ef5c8a5ad212fb'
$ReviewedConflictWorkflowSha256 = '742ec8df3eca6ccb9685eab3995240d61cd003f0597d277c05e56e9ebff90653'
$ReviewedConflictWorkflowBlob = 'd63877df190fcf1fc0ab3e91d91c70144d552582'

function Get-ReviewedConflictTimeout {
    param([string]$WorkflowText)

    $callerBytes = [System.Text.Encoding]::UTF8.GetBytes($WorkflowText + "`n")
    $callerHash = [System.Convert]::ToHexString([System.Security.Cryptography.SHA256]::HashData($callerBytes)).ToLowerInvariant()
    if ($callerHash -cne $ReviewedConflictCallerSha256) {
        return 0
    }

    try {
        $sourcePath = Join-Path $PSScriptRoot '../conductor/tracks/89-harness-security-quality-cicd-hardening/merge-conflict-reconcile-source-20261220.json'
        $sourceFile = Get-Item -LiteralPath $sourcePath -ErrorAction Stop
        if ($sourceFile -isnot [System.IO.FileInfo] -or
            ($sourceFile.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0 -or
            $sourceFile.Length -lt 1 -or $sourceFile.Length -gt 16384) {
            return 0
        }
        $source = Get-Content -LiteralPath $sourcePath -Raw -Encoding utf8 |
            ConvertFrom-Json -Depth 8 -ErrorAction Stop
        if ($source.schema_version -ne 1 -or
            $source.repository -cne 'edithatogo/repository-standards' -or
            $source.revision -cne $ReviewedConflictRevision -or
            $source.path -cne '.github/workflows/reusable-merge-conflict-reconcile.yml' -or
            $source.git_blob -cne $ReviewedConflictWorkflowBlob -or
            $source.sha256 -cne $ReviewedConflictWorkflowSha256 -or
            $source.content -isnot [string]) {
            return 0
        }
        $sourceBytes = [System.Text.Encoding]::UTF8.GetBytes($source.content)
        $sourceHash = [System.Convert]::ToHexString([System.Security.Cryptography.SHA256]::HashData($sourceBytes)).ToLowerInvariant()
        if ($sourceHash -cne $ReviewedConflictWorkflowSha256) {
            return 0
        }
        $timeouts = [regex]::Matches($source.content, '(?m)^    timeout-minutes: ([0-9]+)$')
        if ($timeouts.Count -ne 1 -or $timeouts[0].Groups[1].Value -cne '12') {
            return 0
        }
        return 12
    }
    catch {
        return 0
    }
}

$failures = [System.Collections.Generic.List[string]]::new()
$workflows = Get-ChildItem -LiteralPath ".github/workflows" -File |
    Where-Object { $_.Extension -in ".yml", ".yaml" }

foreach ($workflow in $workflows) {
    $lines = Get-Content -LiteralPath $workflow.FullName
    $text = $lines -join "`n"
    if ($workflow.Name -ceq 'merge-conflict-reconcile.yml' -and
        (Get-ReviewedConflictTimeout -WorkflowText $text) -ne 12) {
        $failures.Add("$($workflow.Name): reviewed source-only caller or source contract changed")
    }

    if ($text -notmatch "(?m)^permissions:\s*$") {
        $failures.Add("$($workflow.Name): missing top-level permissions declaration")
    }
    if ($text -notmatch "(?m)^concurrency:\s*$") {
        $failures.Add("$($workflow.Name): missing top-level concurrency declaration")
    }

    $inJobs = $false
    $jobName = $null
    $jobHasTimeout = $false
    $jobUsesReusable = $false
    for ($index = 0; $index -lt $lines.Count; $index++) {
        $line = $lines[$index]
        if ($line -eq "jobs:") {
            $inJobs = $true
            continue
        }
        if ($inJobs -and $line -match "^  ([A-Za-z0-9_-]+):$") {
            if ($jobName -and -not $jobHasTimeout -and -not $jobUsesReusable) {
                $failures.Add("$($workflow.Name): job '$jobName' is missing timeout-minutes")
            }
            $jobName = $Matches[1]
            $jobHasTimeout = $false
            $jobUsesReusable = $false
            continue
        }
        if ($inJobs -and $jobName -and $line -match "^    uses:\s*\S+") {
            $jobUsesReusable = $true
        }
        if ($inJobs -and $jobName -and $line -match "^    timeout-minutes:\s*(\d+)\s*$") {
            $minutes = [int]$Matches[1]
            if ($minutes -lt 1 -or $minutes -gt 360) {
                $failures.Add("$($workflow.Name): job '$jobName' timeout-minutes must be between 1 and 360")
            }
            $jobHasTimeout = $true
        }
    }
    if ($jobName -and -not $jobHasTimeout -and -not $jobUsesReusable) {
        $failures.Add("$($workflow.Name): job '$jobName' is missing timeout-minutes")
    }

    for ($index = 0; $index -lt $lines.Count; $index++) {
        $line = $lines[$index]
        if ($line -match "uses:\s+([^\s#]+)@([^\s#]+)") {
            $reference = $Matches[2]
            if ($reference -notmatch "^[0-9a-f]{40}$") {
                $failures.Add("$($workflow.Name):$($index + 1): action is not pinned to a full commit SHA")
            }
        }

        if ($line -match "uses:\s+actions/checkout@") {
            $windowEnd = [Math]::Min($index + 6, $lines.Count - 1)
            $window = $lines[$index..$windowEnd] -join "`n"
            if ($window -notmatch "persist-credentials:\s*false") {
                $failures.Add("$($workflow.Name):$($index + 1): checkout must disable persisted credentials")
            }
        }
    }
}

if ($failures.Count -gt 0) {
    $failures | ForEach-Object { Write-Host $_ -ForegroundColor Red }
    exit 1
}

Write-Host "Workflow harness passed for $($workflows.Count) workflows."
exit 0
