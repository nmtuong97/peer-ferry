#requires -Version 5.1
param(
    [ValidateSet('build','init','register','ping')]
    [string]$Action = 'build',
    [ValidateRange(1,600)]
    [int]$TimeoutSeconds = 180,
    [string]$LocalSendPath = $(if ($env:PEERFERRY_LOCALSEND) { $env:PEERFERRY_LOCALSEND } else { 'localsend-cli.exe' }),
    [string]$CodexPath = $(if ($env:PEERFERRY_CODEX) { $env:PEERFERRY_CODEX } else { 'codex.exe' })
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Run on Windows.' }
$Root = Split-Path -Parent $PSScriptRoot
$CargoRoot = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$Bin = if ($env:PEERFERRY_BIN) { $env:PEERFERRY_BIN } else { Join-Path $CargoRoot 'bin\peerferry.exe' }

function Invoke-NativeChecked {
    param([string]$Program, [string[]]$CommandArgs)
    & $Program @CommandArgs
    if ($LASTEXITCODE -ne 0) { throw "$Program exited with code $LASTEXITCODE" }
}

function Resolve-NativeExe {
    param([string]$Name)
    $Command = Get-Command $Name -CommandType Application -ErrorAction Stop | Select-Object -First 1
    if ([IO.Path]::GetExtension($Command.Source) -ine '.exe') {
        throw "Use a native .exe, not a .cmd or .bat wrapper: $Name"
    }
    return $Command.Source
}

switch ($Action) {
    'build' {
        Get-Command cargo,rustc -CommandType Application -ErrorAction Stop | Out-Null
        Push-Location $Root
        try {
            Invoke-NativeChecked 'rustc' @('--version')
            Invoke-NativeChecked 'cargo' @('test','--all-targets')
            Invoke-NativeChecked 'cargo' @('install','--path','.','--root',$CargoRoot)
            Invoke-NativeChecked (Join-Path $CargoRoot 'bin\peerferry.exe') @('--version')
        } finally { Pop-Location }
        Write-Host "Installed at $CargoRoot\bin\peerferry.exe"
    }
    'init' {
        $Local = Resolve-NativeExe $LocalSendPath
        $Codex = Resolve-NativeExe $CodexPath
        Invoke-NativeChecked $Local @('--version')
        Invoke-NativeChecked $Codex @('--version')
        Write-Host 'Use the same private 64-character secret on both devices. Generate it once with peerferry secret.'
        Invoke-NativeChecked $Bin @('init','--node','windows','--peer','mac','--localsend',$Local,'--codex',$Codex)
        Invoke-NativeChecked $Bin @('doctor')
    }
    'register' {
        Invoke-NativeChecked $Bin @('doctor')
        Invoke-NativeChecked $Bin @('register')
    }
    'ping' {
        Invoke-NativeChecked $Bin @('doctor') | Out-Null
        # One submission only. The daemon owns retries.
        $Queued = (Invoke-NativeChecked $Bin @('send', "PeerFerry smoke test: Windows $([DateTime]::UtcNow.ToString('o'))") | Out-String | ConvertFrom-Json)
        $Id = [Guid]::Parse([string]$Queued.id).ToString()
        Write-Host "Message ID: $Id"
        $Timer = [Diagnostics.Stopwatch]::StartNew()
        while ($Timer.Elapsed.TotalSeconds -lt $TimeoutSeconds) {
            $Status = (Invoke-NativeChecked $Bin @('get',$Id) | Out-String | ConvertFrom-Json)
            $State = $Status.record.state
            Write-Host "State: $State"
            if ($State -eq 'delivered') {
                Write-Host 'PASS: authenticated peer ACK received.'
                exit 0
            }
            if ($State -eq 'delivery_unknown') { throw 'FAIL: retry limit or expiry.' }
            if ($State -notin @('queued','awaiting_ack')) { throw 'Unexpected message state.' }
            Start-Sleep -Seconds 2
        }
        Write-Warning "NOT VERIFIED: no ACK within timeout. Do not resubmit automatically. Check peerferry get $Id."
        exit 2
    }
}
