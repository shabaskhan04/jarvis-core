# Stage 14 owner runbook

## Laptop smoke test

Run from the repository root with Python 3.11+, the Rust workspace dependencies cached, and matching llama.cpp source and binaries. Tested with Python 3.14 and llama.cpp b1b770d90d. Put llama-server and llama-quantize on PATH. Keep generated data and all weights outside git.

```bash
set -e
work=$(mktemp -d)
python -m venv "$work/env"
source "$work/env/bin/activate"
pip install torch==2.15.0 --index-url https://download.pytorch.org/whl/cpu
pip install -r training/requirements.txt
curl -fsSL https://codeload.github.com/ggml-org/llama.cpp/tar.gz/b1b770d90d -o "$work/src.tgz"
mkdir "$work/llama"
tar xzf "$work/src.tgz" --strip-components=1 -C "$work/llama"
cargo run --offline -q -p jarvis-gateway --bin jarvis -- schema export
python -m unittest discover training
python training/gen_dataset.py "$work/data" --tiny
python training/train_lora.py "$work/data" "$work/run" --tiny
python training/export.py "$work/run" "$work/llama"
training/verify.sh "$work/data" "$work/run"
python training/manifest.py "$work/run" "$work/models" smoke-1
(cd "$work/models/multi/smoke-1" && sha256sum -c SHA256SUMS)
scripts/check.sh
```

The two-layer CPU fixture builds its tokenizer and learns its base only from training examples, then fits rank-16 LoRA. Smoke success requires conversion, a live single-call clarification through Brain, and measured scores. Inspect `passed` separately. Never install a smoke package.

## Kaggle

1. Generate the full bundle on the laptop. Use a fresh directory. The four datasets contain 6,000 router, 8,000 reader, 3,000 butler and 6,000 extractor examples before the 80/10/10 split. Reader has 30% missing answers. Inspect prefixes and examples before uploading. Optional `--api` uses OPENAI_API_KEY and incurs API charges for English prefix variants only. Never use owner inputs or database exports.
   ```bash
   mkdir "$work/jarvis-training"
   cp training/{train_lora,gen_dataset}.py "$work/jarvis-training/"
   python training/gen_dataset.py "$work/jarvis-training/data"
   ```
2. Create a private Kaggle dataset named jarvis-training with those files and the data subdirectory. Import training/jarvis_kaggle.ipynb, attach that dataset, check the mount path, available quota and disk space, enable internet for packages and base weights, then select a GPU. Leave the default multi task or run separate versions for router, reader, extractor and butler. Multi uses each task's exported system message. Run all cells. Optional private Hub upload requires a new repository name and the HF_TOKEN Kaggle secret.
3. Save a notebook version with outputs. Preserve the entire task folder from /kaggle/working, including run.json and checkpoint directories. Trainer keeps the latest two checkpoints at 100-step intervals and resumes automatically. After a session reset, attach the saved output as jarvis-resume with the same task subdirectory. Only use trusted checkpoints. Unsaved working files can disappear.
4. Download the task folder to a fresh local run directory. Keep the exact generated bundle. Set `run` to that folder and `data` to the original data folder. Run the export on the laptop with the same base revision available. Check dev first using the server below. Reserve test for a final candidate. The default base is Qwen/Qwen2.5-0.5B-Instruct, quantised to Q4_K_M for comparison.
   ```bash
   python training/export.py "$run" "$work/llama"
   llama-server --host 127.0.0.1 --port 18094 -m "$run/base-q4.gguf" --lora "$run/adapter.gguf" -np 1 -c 1024
   ```
   In another terminal with the same variables run `python training/eval_model.py "$data" "$run" --split dev` and `python training/benchmark.py`. Stop that server before running `training/verify.sh "$data" "$run"`. For specialist adapters use `python training/eval_model.py "$data" "$run"` on the running server for diagnostic scores across tasks. A reader-only adapter may fail the router regression. Review butler tone manually.
5. Require 100% grammar-valid JSON, at least 90% correct tools, at least 98% grounded answers and 100% local vault handling. Grounded answers require an exact cited span. No answers scores zero. Inspect argument exact match, abstention precision and recall and extractor micro field F1. The vault probe uses 100 missing labels through Stage 5 with cloud enabled and requires zero model calls. A failed probe stops evaluation. A failed quality gate blocks deployment. The merged file needs its own evaluation before use.
6. Package with `python training/manifest.py "$run" "$work/models" v1`. Preserve the changelog and manifest with the GGUF files. Compare the hashes against the trusted laptop manifest before and after transfer. The SHA256SUMS file must itself come from that trusted source.

## Phone trial

Only after qualification, use the probed private model directory on the phone. Transfer the version folder into a new subdirectory with the service stopped. From that directory verify `sha256sum -c SHA256SUMS` against the trusted copy, or pull the files back for laptop verification if the utility is unavailable. Reject mismatches and keep the previous profile intact. Check llama-server help for LoRA support and use the device-tested context, threads and loopback port. Add `-m base-q4.gguf --lora adapter.gguf` to the tested launch command. Check /lora-adapters locally. With multiple adapters repeat --lora and set per-request lora entries by returned id and scale. Compare against `-m merged-q4.gguf` without LoRA. Stop and revert to the previous profile if memory, thermal or quality checks fail. No Python runs on the phone.
