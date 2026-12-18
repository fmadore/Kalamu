# Compile both installer hooks against a unique disposable registry key. Never
# invoke the real installer or change the user's environment.
param([string]$MakeNSIS = "$env:LOCALAPPDATA\tauri\NSIS\makensis.exe")
$ErrorActionPreference = 'Stop'
$id = [guid]::NewGuid().ToString('N')
$name = "Software\KalamuHookTest-$id"
$temp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "KalamuHookTest-$id")
$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($name)
try {
    $hooks = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../src-tauri/nsis/command-line.nsh')
    $hooks = $hooks.Replace('"Environment"', '"' + $name + '"') -replace '(?m)^\s*SendMessage .*$', ''
    if ($hooks -match '(?im)^[^;\r\n]*Environment') { throw 'Unexpected environment access in hooks' }
    $harness = @'
Unicode true
SilentInstall silent
RequestExecutionLevel user
OutFile "hooks.exe"
Var UpdateMode
!define MANUPRODUCTKEY "@KEY@"
!include "hooks.nsh"
Section
  StrCpy $UpdateMode 0
  ReadRegStr $INSTDIR HKCU "${MANUPRODUCTKEY}" "Folder"
  ReadRegDWORD $0 HKCU "${MANUPRODUCTKEY}" "Install"
  ${If} $0 = 1
    !insertmacro NSIS_HOOK_POSTINSTALL
  ${Else}
    !insertmacro NSIS_HOOK_PREUNINSTALL
  ${EndIf}
SectionEnd
'@
    $hooks | Set-Content -LiteralPath (Join-Path $temp 'hooks.nsh') -Encoding utf8BOM
    $source = Join-Path $temp 'test.nsi'
    $harness.Replace('@KEY@', $name) | Set-Content -LiteralPath $source -Encoding utf8BOM
    & $MakeNSIS /V2 $source
    if ($LASTEXITCODE) { throw 'Could not compile installer hooks' }
    function Invoke-KalamuHookTest([int]$install, [string]$expected) {
        $key.SetValue('Install', $install)
        $process = Start-Process -FilePath (Join-Path $temp 'hooks.exe') -Wait -PassThru -WindowStyle Hidden
        try {
            if ($process.ExitCode) { throw "Hook exited with $($process.ExitCode)" }
        } finally {
            $process.Dispose()
        }
        $actual = $key.GetValue('Path', $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($key.GetValueKind('Path') -ne $kind -or $actual -cne $expected) {
            throw "Expected $kind [$expected], got $($key.GetValueKind('Path')) [$actual]"
        }
    }
    $folder = 'C:\Kalamu Test'
    foreach ($kind in [Microsoft.Win32.RegistryValueKind]::String, [Microsoft.Win32.RegistryValueKind]::ExpandString) {
        $key.SetValue('Folder', $folder)
        foreach ($other in '%USERPROFILE%\bin;C:\Édition', '') {
            $all = if ($other) { "$other;$folder\cli" } else { "$folder\cli" }
            $key.SetValue('Path', $all, $kind)
            Invoke-KalamuHookTest 0 $other
            Invoke-KalamuHookTest 1 $all
        }
        $oversized = 'Z' * 1050 + ";$folder\cli"
        $key.SetValue('Path', $oversized, $kind)
        Invoke-KalamuHookTest 0 $oversized
        $key.SetValue('Folder', 'C:\' + 'a' * 150)
        $key.SetValue('CommandLineOnPath', 1)
        $key.SetValue('Path', 'X' * 890, $kind)
        Invoke-KalamuHookTest 1 ('X' * 890)
    }
    Write-Output 'Installer hooks preserve both PATH types, literal text and oversized values.'
} finally {
    $key.Dispose()
    [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKey($name)
    foreach ($file in 'test.nsi', 'hooks.nsh', 'hooks.exe') {
        $path = Join-Path $temp $file
        for ($i = 0; ; $i++) {
            try { [IO.File]::Delete($path); break } catch {
                if ($i -ge 20) { throw }
                Start-Sleep -Milliseconds 100
            }
        }
    }
    $temp.Delete()
}
