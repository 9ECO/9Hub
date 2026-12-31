# 9Hub installer for Windows.
#
#   PowerShell:      irm https://raw.githubusercontent.com/9eco/9hub/main/install.ps1 | iex
#   Command Prompt:  powershell -ExecutionPolicy Bypass -c "irm https://raw.githubusercontent.com/9eco/9hub/main/install.ps1 | iex"
#
# Downloads the release binary, checks its SHA-256 sum, installs it for the current user (no
# administrator rights) and opens the web app. Run it again to update.
#
# Options (environment variables):
#   NINEHUB_VERSION=v0.4.0       install this release instead of the latest
#   NINEHUB_INSTALL_DIR=DIR      install here instead of %LOCALAPPDATA%\Programs\9hub
#   NINEHUB_NO_MODIFY_PATH=1     do not add the folder to your user PATH
#   NINEHUB_NO_OPEN=1            do not start 9Hub after installing
#   NINEHUB_DOWNLOAD_BASE=URL    folder with the archives and SHA256SUMS.txt (mirrors, tests)

function Install-9Hub {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # the progress bar makes downloads very slow
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    if (-not [Environment]::Is64BitOperatingSystem) { throw '9Hub needs 64-bit Windows.' }
    $target = 'x86_64-pc-windows-msvc' # also runs on Windows 11 on Arm

    $releases = 'https://github.com/9eco/9hub/releases'
    if ($env:NINEHUB_DOWNLOAD_BASE) { $base = $env:NINEHUB_DOWNLOAD_BASE }
    elseif ($env:NINEHUB_VERSION) { $base = "$releases/download/v$($env:NINEHUB_VERSION -replace '^v', '')" }
    else { $base = "$releases/latest/download" }

    $tmp = Join-Path ([IO.Path]::GetTempPath()) "9hub-$([Guid]::NewGuid())"
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        $sums = Join-Path $tmp 'SHA256SUMS.txt'
        Invoke-WebRequest -UseBasicParsing "$base/SHA256SUMS.txt" -OutFile $sums
        # The sums file names the archive with its version, so "latest" needs no API call.
        $match = Select-String -Path $sums -Pattern "^([0-9a-f]{64})\s+\*?(9hub-v[0-9A-Za-z.+-]+-$target\.zip)\s*$" | Select-Object -First 1
        if (-not $match) { throw "This release has no 9hub build for $target." }
        $want = $match.Matches[0].Groups[1].Value
        $archive = $match.Matches[0].Groups[2].Value

        Write-Host "Downloading $archive"
        $zip = Join-Path $tmp $archive
        Invoke-WebRequest -UseBasicParsing "$base/$archive" -OutFile $zip
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $want) {
            throw "$archive does not match its SHA-256 sum; nothing was installed."
        }
        Expand-Archive $zip -DestinationPath $tmp
        $new = Join-Path $tmp "$($archive -replace '\.zip$', '')\9hub.exe"

        $dir = if ($env:NINEHUB_INSTALL_DIR) { $env:NINEHUB_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\9hub' }
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $dir = (Resolve-Path $dir).ProviderPath
        $exe = Join-Path $dir '9hub.exe'
        # Windows cannot overwrite a running program, but it can rename it.
        Get-ChildItem $dir -Filter '9hub.old-*.exe' | Remove-Item -Force -ErrorAction SilentlyContinue
        if (Test-Path $exe) { Rename-Item $exe "9hub.old-$([Guid]::NewGuid().ToString('N')).exe" }
        Copy-Item $new $exe
        $version = & $exe --version
        if ($LASTEXITCODE -ne 0) { throw 'The installed binary does not run on this system.' }
        Write-Host "Installed $version to $exe"
    }
    finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }

    if (($env:Path -split ';') -notcontains $dir) {
        if ($env:NINEHUB_NO_MODIFY_PATH) {
            Write-Host "Add $dir to your PATH."
        }
        else {
            # Read and write the raw value: entries like %USERPROFILE%\bin must stay unexpanded.
            $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
            try {
                $raw = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
                if (($raw -split ';') -notcontains $dir) {
                    $key.SetValue('Path', (@($raw.TrimEnd(';'), $dir) | Where-Object { $_ }) -join ';', 'ExpandString')
                }
            }
            finally { $key.Dispose() }
            # Setting any variable through .NET tells running programs to reload the environment.
            [Environment]::SetEnvironmentVariable('NINEHUB_PATH_REFRESH', '1', 'User')
            [Environment]::SetEnvironmentVariable('NINEHUB_PATH_REFRESH', $null, 'User')
            $env:Path = "$dir;$env:Path"
            Write-Host "Added $dir to your PATH. Open a new terminal before you type 9hub."
        }
    }

    if ($env:NINEHUB_NO_OPEN -or $env:CI) { Write-Host 'Start it with: 9hub' }
    else { & $exe open }
}

Install-9Hub
