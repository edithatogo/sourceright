[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
# This single reviewed reusable job checks out central source only. Its exact
# source bytes are retained with the adoption record so the timeout policy stays
# offline and bound to the same immutable revision as the caller.
$ReviewedConflictRevision = '815472862ddc38564816363f1d7d98a9a83306dd'
$ReviewedConflictReference = "edithatogo/repository-standards/.github/workflows/reusable-merge-conflict-reconcile.yml@$ReviewedConflictRevision"
$ReviewedConflictCallerSha256 = 'dd7a3c925314a5f9ad4f33601e1b7963678e1dd56d84819a61847c69418ae530'
$ReviewedConflictWorkflowSha256 = '6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4'
$ReviewedConflictWorkflowBlob = '8f05c4e0f48445c1c45da0027a9f3541a2dd49f2'

function Get-ReviewedConflictTimeout {
    param([string]$WorkflowText)

    $callerBytes = [System.Text.Encoding]::UTF8.GetBytes($WorkflowText + "`n")
    $callerHash = [System.Convert]::ToHexString([System.Security.Cryptography.SHA256]::HashData($callerBytes)).ToLowerInvariant()
    if ($callerHash -cne $ReviewedConflictCallerSha256) {
        return 0
    }

    try {
        $sourcePath = Join-Path $PSScriptRoot '../conductor/tracks/89-harness-security-quality-cicd-hardening/merge-conflict-reconcile-source-20261202.json'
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
    $reviewedConflictTimeout = 0
    if ($workflow.Name -ceq 'merge-conflict-reconcile.yml') {
        $reviewedConflictTimeout = Get-ReviewedConflictTimeout -WorkflowText $text
        if ($reviewedConflictTimeout -ne 12) {
            $failures.Add("$($workflow.Name): reviewed source-only caller or source contract changed")
        }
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
    for ($index = 0; $index -lt $lines.Count; $index++) {
        $line = $lines[$index]
        if ($line -eq "jobs:") {
            $inJobs = $true
            continue
        }
        if ($inJobs -and $line -match "^  ([A-Za-z0-9_-]+):$") {
            if ($jobName -and -not $jobHasTimeout) {
                $failures.Add("$($workflow.Name): job '$jobName' is missing timeout-minutes")
            }
            $jobName = $Matches[1]
            $jobHasTimeout = $false
            continue
        }
        if ($inJobs -and $jobName -and $line -match "^    uses:\s*(.*)$") {
            $reference = $Matches[1]
            if ($jobName -ceq 'reconcile' -and
                $reference -ceq $ReviewedConflictReference -and
                $reviewedConflictTimeout -eq 12) {
                $jobHasTimeout = $true
            }
            else {
                $failures.Add("$($workflow.Name): job '$jobName' uses an unreviewed or unbounded reusable workflow")
            }
        }
        if ($inJobs -and $jobName -and $line -match "^    timeout-minutes:\s*(\d+)\s*$") {
            $minutes = [int]$Matches[1]
            if ($minutes -lt 1 -or $minutes -gt 360) {
                $failures.Add("$($workflow.Name): job '$jobName' timeout-minutes must be between 1 and 360")
            }
            $jobHasTimeout = $true
        }
    }
    if ($jobName -and -not $jobHasTimeout) {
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
