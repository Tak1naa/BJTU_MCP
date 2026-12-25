#!/usr/bin/env bash
set -euo pipefail
umask 077
base="$(cd "$(dirname "$0")" && pwd)"
root="${XDG_DATA_HOME:-$HOME/.local/share}/campus-portal/memu"
mkdir -p "$root/model"
uv venv --allow-existing --python 3.13 "$root/.venv"
uv pip install --python "$root/.venv/bin/python" -r "$base/requirements.txt"
url=https://huggingface.co/Xenova/bge-small-zh-v1.5/resolve/75c43b069aac4d136ba6bc1122f995fedcfd2781
for path in tokenizer.json onnx/model_quantized.onnx; do
  file="$root/model/${path##*/}"
  if [[ ! -s "$file" ]]; then
    curl --fail --location --retry 2 "$url/$path" -o "$file.tmp"
    mv "$file.tmp" "$file"
  fi
done
(cd "$root/model"; sha256sum -c <<'SUM'
15b717c382bcb518ba457b93ea6850ede7f4f1cd8937454aa06972366cd19bcc  model_quantized.onnx
48cea5d44424912a6fd1ea647bf4fe50b55ab8b1e5879c3275f80e339e8fae26  tokenizer.json
SUM
)
install -m 600 "$base/index.py" "$root/index.py"
