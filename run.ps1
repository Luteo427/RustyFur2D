$ErrorActionPreference = 'Stop'
$taskCargo = Get-Command cargo -ErrorAction SilentlyContinue
$taskCargoPath = if ($taskCargo) {
    $taskCargo.Source
} else {
    Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
}
if (-not (Test-Path -LiteralPath $taskCargoPath)) {
    throw 'Cargo not found. Install Rust from https://rust-lang.org/tools/install/'
}

$taskBuildArgs = @()
$taskEditorArgs = @()
$taskReadEditorArgs = $false
foreach ($taskArg in $args) {
    if ($taskArg -eq '--' -and -not $taskReadEditorArgs) {
        $taskReadEditorArgs = $true
    } elseif ($taskReadEditorArgs -or $taskArg -in @('--editor', '--game', '--validate', '--project')) {
        $taskReadEditorArgs = $true
        $taskEditorArgs += $taskArg
    } else {
        $taskBuildArgs += $taskArg
    }
}

Push-Location $PSScriptRoot
try {
    $taskBinary = $null
    & $taskCargoPath build -p sandbox --bin sandbox --message-format=json-render-diagnostics @taskBuildArgs |
        ForEach-Object {
            $taskEvent = ConvertFrom-Json -InputObject $_
            if ($taskEvent.reason -eq 'compiler-message' -and $taskEvent.message.rendered) {
                [Console]::Error.Write($taskEvent.message.rendered)
            }
            if ($taskEvent.reason -eq 'compiler-artifact' -and $taskEvent.executable -and $taskEvent.target.name -eq 'sandbox') {
                $taskBinary = $taskEvent.executable
            }
        }
    if ($LASTEXITCODE -ne 0 -or -not $taskBinary) {
        throw 'Sandbox build failed. If an older sandbox.exe is running directly from target, close it and retry.'
    }

    $taskRunDir = Join-Path ([System.IO.Path]::GetTempPath()) ('RustyFur2D-' + [Guid]::NewGuid().ToString('N'))
    $taskRunBinary = Join-Path $taskRunDir 'sandbox.exe'
    $null = New-Item -ItemType Directory -Path $taskRunDir
    try {
        Copy-Item -LiteralPath $taskBinary -Destination $taskRunBinary
        Write-Host "Launching RustyFur2D from current build ($taskBinary)"
        & $taskRunBinary @taskEditorArgs
        if ($LASTEXITCODE -ne 0) { throw "Sandbox exited with code $LASTEXITCODE" }
    } finally {
        Remove-Item -LiteralPath $taskRunBinary -ErrorAction SilentlyContinue
        if (-not (Test-Path -LiteralPath $taskRunBinary)) {
            Remove-Item -LiteralPath $taskRunDir -ErrorAction SilentlyContinue
        }
    }
} finally {
    Pop-Location
}
