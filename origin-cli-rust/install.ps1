& {
    $ErrorActionPreference = 'Stop'

    function Invoke-OriginBuildStep {
        param([string]$Program, [string[]]$Arguments)
        & $Program @Arguments
        if ($LASTEXITCODE -ne 0) { throw "$Program failed with exit code $LASTEXITCODE." }
    }

    $repo = if ($env:ORIGIN_SOURCE_REPO) { $env:ORIGIN_SOURCE_REPO } else { 'https://github.com/Transductive/origin-cli.git' }
    $ref = if ($env:ORIGIN_SOURCE_REF) { $env:ORIGIN_SOURCE_REF } else { 'main' }
    $installRoot = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $binDir = [IO.Path]::GetFullPath((Join-Path $installRoot 'bin'))
    $sourceRoot = [IO.Path]::GetFullPath((Join-Path ([IO.Path]::GetTempPath()) ('origin-install-' + [guid]::NewGuid())))
    $source = Join-Path $sourceRoot 'source'
    $useDocker = $env:ORIGIN_INSTALL_WITH_DOCKER -eq '1'
    Get-Command git -ErrorAction Stop | Out-Null
    if ($useDocker) { Get-Command docker -ErrorAction Stop | Out-Null }
    else { Get-Command cargo -ErrorAction Stop | Out-Null }

    New-Item -ItemType Directory -Path $sourceRoot | Out-Null
    try {
        Invoke-OriginBuildStep git @('clone', '--depth', '1', '--filter=blob:none', '--sparse', '--branch', $ref, '--', $repo, $source)
        Invoke-OriginBuildStep git @('-C', $source, 'sparse-checkout', 'set', 'origin-cli-rust')
        Invoke-OriginBuildStep git @('-C', $source, 'rev-parse', '--short', 'HEAD')

        if ($useDocker) {
            $output = Join-Path $sourceRoot 'windows'
            Invoke-OriginBuildStep docker @('build', '--target', 'public-windows-artifact', '-f', (Join-Path $source 'origin-cli-rust/Dockerfile'), '--output', "type=local,dest=$output", $source)
            New-Item -ItemType Directory -Path $binDir -Force | Out-Null
            Copy-Item -LiteralPath (Join-Path $output 'origin.exe') -Destination (Join-Path $binDir 'origin.exe') -Force
        } else {
            Invoke-OriginBuildStep cargo @('install', '--locked', '--force', '--path', (Join-Path $source 'origin-cli-rust'), '--bin', 'origin', '--root', $installRoot)
        }

        Invoke-OriginBuildStep (Join-Path $binDir 'origin.exe') @('--version')
        $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($userPath -split ';') -notcontains $binDir) {
            $newPath = if ($userPath) { "$binDir;$userPath" } else { $binDir }
            [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
        }
        if (($env:Path -split ';') -notcontains $binDir) { $env:Path = "$binDir;$env:Path" }
    } finally {
        $resolved = (Resolve-Path -LiteralPath $sourceRoot -ErrorAction SilentlyContinue).ProviderPath
        if ($resolved -eq $sourceRoot) { Remove-Item -LiteralPath $resolved -Recurse -Force }
    }
}
