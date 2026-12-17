<#
Times Kalamu's offline OCR models on this PC, on the processor and on each device the
graphics-processor builds find, with the arguments the app gives (crates/offline/src/vision/mod.rs),
so a decision about which device the app may use rests on measurements
(docs/decisions/2026-11-06-ocr-graphics-processor.md).

Downloads into -Work (default: %TEMP%\kalamu-ocr-bench) the llama.cpp builds pinned in
scripts/llama.json at -Ref (default: main), the two models at their pinned revisions and the
sample page, each checked against its SHA-256; about 2.6 GB, kept for a second run. To compare
two llama.cpp releases, run it once with each commit or branch that pins one (-Ref): each
release's programs are kept apart. Needs nothing installed: Windows'
curl.exe and tar.exe do the work. Run in PowerShell, from anywhere:

  powershell -ExecutionPolicy Bypass -File bench-ocr-devices.ps1

or, without the repository:

  irm https://raw.githubusercontent.com/fmadore/Kalamu/main/scripts/bench-ocr-devices.ps1 -OutFile bench.ps1
  powershell -ExecutionPolicy Bypass -File bench.ps1

It prints one line per run (seconds, the image's seconds and tokens, whether the page's title was
read, blocks placed) and keeps each answer and the program's log in -Work\out. A wrong answer is
as important as a slow one. Kalamu starts the program for each page, so every run here pays what
a page pays in the app, the Vulkan build's shaders compiled at its start included (llama.cpp
1.2.0 and later); -Repeat reads the page more than once, to tell that from chance.
#>
param(
	[string]$Work = (Join-Path $env:TEMP 'kalamu-ocr-bench'),
	# Also time the OpenCL test build (Windows ARM64 only), from a llama.yml run's artifact
	# unpacked into this folder.
	[string]$OpenClDir = '',
	# The models to time: lightonocr, glm-ocr or both.
	[string[]]$Models = @('lightonocr', 'glm-ocr'),
	# Time the processor build only.
	[switch]$ProcessorOnly,
	# The commit, branch or tag of Kalamu whose scripts/llama.json names the release to time.
	[string]$Ref = 'main',
	# How many times each page is read.
	[int]$Repeat = 1
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# The release scripts/llama.json pins at -Ref, and its archives' SHA-256.
$pin = (Invoke-WebRequest -UseBasicParsing "https://raw.githubusercontent.com/fmadore/Kalamu/$Ref/scripts/llama.json").Content | ConvertFrom-Json
$release = $pin.release
$tag = $pin.version
# As crates/offline/src/vision/mod.rs pins them, with each model's `image_max_tokens`.
$modelFiles = @(
	@{ repo = 'prithivMLmods/LightOnOCR-3-1B-GGUF'; rev = 'ff5c331ec2cfee9de1c8054c21ccf88b8c5b0faa'; file = 'LightOnOCR-3-1B.Q8_0.gguf'; sha = '2cf9771aaf236a1c25f389a344510c9ad4daa863e5fdd82651cf7d7834fede1c' },
	@{ repo = 'prithivMLmods/LightOnOCR-3-1B-GGUF'; rev = 'ff5c331ec2cfee9de1c8054c21ccf88b8c5b0faa'; file = 'LightOnOCR-3-1B.mmproj-q8_0.gguf'; sha = '7bbf40e6f3e91626843fdcbba67c7fe774821f3f0c537dcc8c769026a528839a' },
	@{ repo = 'ggml-org/GLM-OCR-GGUF'; rev = '65a42de1148dbed2297e922b5dbc7d9b70c36578'; file = 'GLM-OCR-Q8_0.gguf'; sha = '45bc244a6446aff850521dc41f18bc8d7105ad5f0c2c8c28af04e7cc4f4d50b1' },
	@{ repo = 'ggml-org/GLM-OCR-GGUF'; rev = '65a42de1148dbed2297e922b5dbc7d9b70c36578'; file = 'mmproj-GLM-OCR-Q8_0.gguf'; sha = '9c4b58e33e316ed142eb5dcb41abec3844d3e6e5dc361ffb782c3fa9d175141f' }
)
$page = @{ url = 'https://raw.githubusercontent.com/fmadore/Kalamu/main/samples/bulletin-page.jpg' }

function Get-Checked([string]$url, [string]$path, [string]$sha) {
	if (Test-Path $path) {
		if (-not $sha -or (Get-FileHash -Algorithm SHA256 $path).Hash -eq $sha) { return }
	}
	Write-Host "Downloading $(Split-Path $path -Leaf)"
	& curl.exe -fsSL --retry 5 --retry-delay 10 -o $path $url
	if ($LASTEXITCODE -ne 0) { throw "Could not download $url" }
	if ($sha) {
		$actual = (Get-FileHash -Algorithm SHA256 $path).Hash
		if ($actual -ne $sha) { Remove-Item $path; throw "$path has SHA-256 $actual, expected $sha" }
	}
}

$triple = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
$bin = Join-Path $Work "bin-$tag"
$modelDir = Join-Path $Work 'models'
$out = Join-Path $Work 'out'
New-Item -ItemType Directory -Force $bin, $modelDir, $out | Out-Null

foreach ($kind in 'archives', 'vulkan') {
	$name = if ($kind -eq 'archives') { "llama-$tag-$triple.zip" } else { "llama-vulkan-$tag-$triple.zip" }
	$zip = Join-Path $Work $name
	Get-Checked "https://github.com/fmadore/Kalamu/releases/download/$release/$name" $zip $pin.$kind.$triple.sha256
	& "$env:SystemRoot\System32\tar.exe" -xf $zip -C $bin
}
foreach ($m in $modelFiles) {
	Get-Checked "https://huggingface.co/$($m.repo)/resolve/$($m.rev)/$($m.file)" (Join-Path $modelDir $m.file) $m.sha
}
$pagePath = Join-Path $Work 'bulletin-page.jpg'
Get-Checked $page.url $pagePath ''

# As crates/offline/src/cpu.rs: half the logical processors on x64, all but one on ARM64, 1 to 8.
$logical = [Environment]::ProcessorCount
$threads = if ($triple -like 'x86_64*') { [math]::Floor($logical / 2) } else { $logical - 1 }
$threads = [math]::Max(1, [math]::Min(8, $threads))

$cpuName = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
Write-Host ""
Write-Host "llama.cpp $tag (release $release): $((& (Join-Path $bin 'llama-mtmd-cli.exe') --version 2>&1 | Out-String).Trim())"
Write-Host "Processor: $cpuName ($logical logical, $threads threads)"
Get-CimInstance Win32_VideoController | ForEach-Object { Write-Host "Graphics: $($_.Name), driver $($_.DriverVersion)" }

function Get-Devices([string]$program) {
	$listed = & $program --list-devices 2>&1 | Out-String
	Write-Host $listed.Trim()
	$listed -split "`n" | ForEach-Object {
		if ($_ -match '^\s+(\S+): (.+) \((\d+) MiB') { $Matches[1] }
	}
}

function Invoke-Page([string]$label, [string]$program, [string]$device, [string]$name, [string]$model, [string]$encoder, [int]$tokens, [string]$prompt, [int]$run) {
	$arguments = @('-m', (Join-Path $modelDir $model), '--mmproj', (Join-Path $modelDir $encoder),
		'--image', $pagePath, '--image-max-tokens', "$tokens", '-p', "<__media__>$prompt`n", '--jinja', '--temp', '0',
		'-n', '6144', '-c', '10240', '-b', '4096', '-ub', '4096', '-t', "$threads", '-ngl', '99',
		'--no-warmup')
	if ($device) { $arguments += @('--device', $device) }
	# The label names the device (`vulkan:Vulkan0`): a colon, among others, is refused in a
	# Windows file name.
	$file = ($label -replace '[<>:"/\\|?*]', '-') + "-$tag-$name-$run"
	$answer = Join-Path $out "$file.txt"
	$log = Join-Path $out "$file.log"
	$watch = [Diagnostics.Stopwatch]::StartNew()
	$p = Start-Process -FilePath $program -ArgumentList ($arguments | ForEach-Object { '"' + ($_ -replace '"', '\"') + '"' }) `
		-NoNewWindow -Wait -PassThru -RedirectStandardOutput $answer -RedirectStandardError $log
	$watch.Stop()
	$text = Get-Content -Raw -Encoding UTF8 $answer
	$title = [bool]($text -match '(?i)bulletin')
	$blocks = ([regex]::Matches($text, '(?m)^!\[[a-z_+]+\]\(\d+, ?\d+, ?\d+, ?\d+\)')).Count
	$encoding = (Select-String -Path $log -Pattern 'encoding done in (\d+) ms' | Select-Object -Last 1).Matches.Groups[1].Value
	$read = (Select-String -Path $log -Pattern 'prompt eval time = .* / *(\d+) tokens' | Select-Object -Last 1).Matches.Groups[1].Value
	[pscustomobject]@{
		Llama = $tag; Build = $label; Model = $name; Seconds = [math]::Round($watch.Elapsed.TotalSeconds, 1)
		ImageSeconds = if ($encoding) { [math]::Round([int]$encoding / 1000, 1) } else { $null }
		TokensRead = $read
		Exit = $p.ExitCode; TitleRead = $title; Blocks = $blocks
	}
}

function Invoke-Both([string]$label, [string]$program, [string]$device) {
	foreach ($run in 1..$Repeat) {
		if ($Models -contains 'lightonocr') {
			Invoke-Page $label $program $device 'lightonocr' 'LightOnOCR-3-1B.Q8_0.gguf' 'LightOnOCR-3-1B.mmproj-q8_0.gguf' 3025 'grounding' $run
		}
		if ($Models -contains 'glm-ocr') {
			Invoke-Page $label $program $device 'glm-ocr' 'GLM-OCR-Q8_0.gguf' 'mmproj-GLM-OCR-Q8_0.gguf' 4096 'Text Recognition:' $run
		}
	}
}

$results = @()
$results += Invoke-Both 'cpu' (Join-Path $bin 'llama-mtmd-cli.exe') ''
if (-not $ProcessorOnly) {
	Write-Host ""
	Write-Host "Vulkan build:"
	$vulkan = Join-Path $bin 'llama-mtmd-cli-vulkan.exe'
	foreach ($device in (Get-Devices $vulkan)) {
		$results += Invoke-Both "vulkan:$device" $vulkan $device
	}
}
if ($OpenClDir -and -not $ProcessorOnly) {
	Write-Host ""
	Write-Host "OpenCL test build:"
	$opencl = Join-Path $OpenClDir 'llama-mtmd-cli-opencl.exe'
	foreach ($device in (Get-Devices $opencl)) {
		$results += Invoke-Both "opencl:$device" $opencl $device
	}
}
Write-Host ""
$results | Format-Table -AutoSize
Write-Host "Answers and logs: $out"
