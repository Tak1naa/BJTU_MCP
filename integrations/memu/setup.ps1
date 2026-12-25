$ErrorActionPreference = 'Stop'
$base = if ($env:XDG_DATA_HOME) { $env:XDG_DATA_HOME } else { $env:LOCALAPPDATA }
$root = Join-Path $base 'campus-portal\memu'
$model = Join-Path $root 'model'
New-Item -ItemType Directory -Force -Path $model | Out-Null
py -3.13 -m venv "$root\.venv"
if ($LASTEXITCODE) { throw 'Python 3.13 required' }
$python = Join-Path $root '.venv\Scripts\python.exe'
& $python -m pip install -r "$PSScriptRoot\requirements.txt" cryptography
if ($LASTEXITCODE) { throw 'Dependency installation failed' }
$url = 'https://huggingface.co/Xenova/bge-small-zh-v1.5/resolve/75c43b069aac4d136ba6bc1122f995fedcfd2781'
$files = @{
    'onnx/model_quantized.onnx' = '15b717c382bcb518ba457b93ea6850ede7f4f1cd8937454aa06972366cd19bcc'
    'tokenizer.json' = '48cea5d44424912a6fd1ea647bf4fe50b55ab8b1e5879c3275f80e339e8fae26'
}
foreach ($key in $files.Keys) {
    $file = Join-Path $model (Split-Path $key -Leaf)
    Invoke-WebRequest -UseBasicParsing -Uri "$url/$key" -OutFile "$file.tmp"
    if ((Get-FileHash -LiteralPath "$file.tmp" -Algorithm SHA256).Hash -ne $files[$key]) { throw 'Model hash mismatch' }
    Move-Item -Force -LiteralPath "$file.tmp" -Destination $file
}
Copy-Item -LiteralPath "$PSScriptRoot\index.py" -Destination $root
