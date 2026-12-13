"""Score a local server. Persist aggregates only."""
import argparse
import json
from pathlib import Path
import subprocess
import urllib.request
from gen_dataset import ROOT, blocks_key, compact, contract, digest, tool_ok, validate

SERVER = "http://127.0.0.1:18094"
LOCAL = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def request(path, body=None):
    req = urllib.request.Request(SERVER+path,
        data=None if body is None else compact(body).encode(),
        headers={"Content-Type":"application/json"})
    with LOCAL.open(req, timeout=60) as response:
        return json.loads(response.read(65536))


def predict(row, c):
    task = row["task"]
    body = dict(messages=[dict(role="system",content=c["system"][task]),
                          dict(role="user",content=compact(row["data"]))],
                temperature=0, max_tokens=192)
    if task == "router":
        body["grammar"] = c["grammar"]
    return request("/v1/chat/completions", body)["choices"][0]["message"]["content"].strip()


def score(rows, outputs, vault, c):
    routed = valid = tools = args = 0
    answered = grounded = missing = abstained = correct = 0
    fields = predicted = matches = 0
    for row, output in zip(rows, outputs, strict=True):
        gold = row["answer"]
        try:
            obj = json.loads(output)
        except ValueError:
            obj = None
        if row["task"] == "router":
            routed += 1
            if tool_ok(c, obj) and compact(obj) == output:
                valid += 1
                target = json.loads(gold)
                tools += obj["tool"] == target["tool"]
                args += obj["args"] == target["args"]
        elif row["task"] == "reader":
            missing += gold == "NOT_FOUND"
            if output == "NOT_FOUND":
                abstained += 1
                correct += gold == output
            else:
                answered += 1
                # Stricter than runtime lexical support. Require an exact cited span.
                body, _, end = output.rpartition(" [")
                grounded += any(body.strip() and body in source and end == f"{i}]"
                                for i,source in row["data"][blocks_key(c)])
        elif row["task"] == "extractor":
            target = json.loads(gold)
            fields += len(target)
            if isinstance(obj, dict):
                predicted += len(obj)
                matches += sum(k in obj and obj[k] == v for k,v in target.items())
    metrics = dict(router_n=routed, json_valid=valid/max(1,routed),
        tool_accuracy=tools/max(1,routed), argument_exact=args/max(1,routed),
        reader_answers=answered, groundedness=grounded/max(1,answered),
        abstention_precision=correct/max(1,abstained), abstention_recall=correct/max(1,missing),
        extractor_field_f1=2*matches/max(1,fields+predicted), vault_local=vault)
    metrics["passed"] = (metrics["json_valid"] == 1 and metrics["tool_accuracy"] >= .9
                         and metrics["groundedness"] >= .98 and vault == 1)
    return metrics


def evaluate(data, run, split):
    c = contract()
    meta = json.loads((run/"run.json").read_text())
    if c != json.loads((data/"schema.json").read_text()) or any(
            digest(data/k) != v for k,v in meta["hashes"].items()):
        raise ValueError("data or runtime drift")
    adapters = request("/lora-adapters")
    if (len(adapters) != 1 or adapters[0]["scale"] != 1 or
            Path(adapters[0]["path"]).resolve() != (run/"adapter.gguf").resolve()):
        raise ValueError("wrong adapter")
    result = subprocess.run(["cargo","test","--offline","-q","-p","jarvis-brain",
        "--lib","stage14_vault_holdout"],cwd=ROOT, capture_output=True,timeout=180)
    if result.returncode or b"1 passed" not in result.stdout:
        raise ValueError("vault gate failed")
    rows = [json.loads(line) for line in (data/(split+".jsonl")).read_text().splitlines()]
    rows = [r for r in rows if r["task"] != "butler"]
    for row in rows:
        validate(c,row)
    metrics = score(rows, map(lambda row: predict(row,c), rows), 1, c)
    metrics["files"] = {name:digest(run/name) for name in ["adapter.gguf","base-q4.gguf","merged-q4.gguf"]}
    metrics["split"] = split
    (run/(split+".json")).write_text(compact(metrics))
    print(json.dumps(metrics,indent=2))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("data", type=Path)
    p.add_argument("run", type=Path)
    p.add_argument("--split", choices=["dev","test"], default="test")
    evaluate(**vars(p.parse_args()))
