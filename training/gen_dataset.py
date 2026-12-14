"""Generate only synthetic behaviour examples, never read a user database."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import random
import re
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
SIZES = dict(router=6000, reader=8000, butler=3000, extractor=6000)
STEMS = ["", "please ", "could you ", "kindly ", "plese ", "would you ",
         "hey ", "can you uh ", "i need you to ", "when you can "]


def contract():
    return json.loads(subprocess.check_output([
        "cargo", "run", "--offline", "-q", "-p", "jarvis-gateway", "--bin",
        "jarvis", "--", "schema", "export"], cwd=ROOT, timeout=180))


def compact(obj):
    return json.dumps(obj, separators=(",", ":"), sort_keys=False)


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def paraphrases():
    # No variable user inputs enter this request.
    payload = {"model": "gpt-4.1", "messages": [{"role": "user", "content":
        "Give seven different short polite English request prefixes like please or "
        "could you, including informal voice variants. One per line, letters and spaces only."}]}
    req = urllib.request.Request("https://api.openai.com/v1/chat/completions",
        data=compact(payload).encode(), headers={"Content-Type": "application/json"})
    req.add_unredirected_header("Authorization", "Bearer " + os.environ["OPENAI_API_KEY"])
    with urllib.request.urlopen(req, timeout=30) as response:
        lines = json.loads(response.read(16384))["choices"][0]["message"]["content"].splitlines()
    stems = [""] + [s.strip().lower()+" " for s in lines] + STEMS[-2:]
    if len(set(stems)) != 10 or len(stems) != 10 or not all(
            re.fullmatch("[a-z ]{2,48}", s) for s in stems[1:]):
        raise ValueError("invalid prefix set")
    return stems


def tool_ok(c, obj):
    if not isinstance(obj, dict) or set(obj) != {"tool", "args"}:
        return False
    name, args = obj["tool"], obj["args"]
    return (isinstance(name, str) and name in c["tools"] and isinstance(args, dict)
            and list(args) == c["tools"][name] and all(
                isinstance(v, str) and v.strip() and len(v) <= 512 and
                not re.search(r'["\\\x00-\x1f\x7f]', v) for v in args.values()))


def validate(c, row):
    task, data, a = row["task"], row["data"], row["answer"]
    ok = task in c["system"] and isinstance(a, str) and 0 < len(a) <= 2048
    if task == "router":
        obj = json.loads(a)
        ok &= tool_ok(c, obj) and obj["tool"] not in ("vault_put", "vault_get", "cloud")
        ok &= set(data) == {"request"} and compact(obj) == a
    elif task == "reader":
        ok &= set(data) == set(c["reader"])
        blocks = data[blocks_key(c)]
        ok &= all(type(i) is int and isinstance(s, str) for i, s in blocks)
        ok &= a == "NOT_FOUND" or any(a == f"{s} [{i}]" for i, s in blocks)
    elif task == "extractor":
        obj = json.loads(a)
        ok &= set(obj) == set(c["extractor"]) and obj["subject"] == "user"
        ok &= all((ty == "String" and isinstance(obj[k],str)) or
                  (ty == "Option<i64>" and obj[k] is None)
                  for k,ty in c["extractor"].items())
        ok &= obj["event_time"] is None and obj["value"] in data["statement"]
        if obj["key"] == "birthday":
            ok &= obj["ftype"] == "date" and datetime.date.fromisoformat(obj["value"]).isoformat() == obj["value"]
        else:
            ok &= obj["key"] in ("city", "name") and obj["ftype"] == "text" and obj["value"].isalpha()
    elif task == "butler":
        ok &= set(data) == {"request", "turns"} and not data["turns"]
    if not ok:
        raise ValueError("invalid synthetic example")


def blocks_key(c):
    return next(k for k, v in c["reader"].items() if isinstance(v, list))


def example(c, task, stem, group, i, n):
    item = f"parcel {n}"
    if task == "router":
        query, name, args = [
            ("save note "+item, "remember", {"text": item}),
            ("find "+item, "search", {"query": item}),
            ("look up "+item, "recall", {"query": item}),
            ("notify me tomorrow to ship "+item, "remind", {"when":"tomorrow","text":"ship "+item}),
            ("repeat daily to check "+item, "schedule", {"when":"daily","text":"check "+item}),
            ("explain "+item, "chat", {}),
            ("which one did you mean for "+item, "clarify", {}),
            ("predict the future of "+item, "abstain", {}),
        ][i % 8 if i % 10 < 8 else 6]
        if i == 10:
            query, name, args = "show status", "device", {"action":"status"}
        if name == "clarify" and i == 8:
            query = ["which one was that", "which one did you say", "which did you mean",
                     "what did you mean", "which one again", "which one was it",
                     "which one do you mean", "which one is it", "which is that",
                     "which of these"][group]
        return {"request":stem+query}, compact(dict(tool=name,args=args))
    if task == "reader":
        code = f"BOX-{(n*7919)%100003:05}"
        hit = f"{item} has tag {code}"
        blocks = [[1, f"parcel {n+1} has tag {code}B"], [2, f"{item} weighs 2 kg"]]
        answer = "NOT_FOUND"
        if i % 10 >= 3:
            index = n % 3
            blocks.insert(index, [3, hit])
            for j, block in enumerate(blocks, 1):
                block[0] = j
            answer = f"{hit} [{index+1}]"
        return {k: blocks if isinstance(v, list) else stem+"give the tag for "+item
                for k, v in c["reader"].items()}, answer
    if task == "butler":
        request, answer = [
            ("wish team {} luck", "Best of luck to team {}!"),
            ("welcome guest {}", "Welcome, guest {}."),
            ("thank group {}", "Thank you, group {}."),
            ("say goodbye to visitor {}", "Goodbye, visitor {}. Safe travels.")
        ][i % 4]
        return {"request":stem+request.format(n), "turns":[]}, answer.format(n)
    value = "Ari"+"".join(chr(97+n//26**j%26) for j in range(3))
    key, prefix = [("city","I reside in "), ("name","I am called "),
                   ("birthday","I was born on ")][i%3]
    if key == "birthday":
        value = str(datetime.date(1970,1,1)+datetime.timedelta(days=n))
    intro = ["", "For the record, ", "Just so you know, ", "Actually ", "Uh ",
             "To clarify, ", "In fact ", "Well ", "Let me add that ", "By the way "][group]
    return {"statement":intro+prefix+value}, compact(dict(subject="user",key=key,
        value=value,ftype="date" if key=="birthday" else "text",event_time=None))


def generate(c, tiny=False, stems=STEMS):
    splits = {"train":[], "dev":[], "test":[]}
    seen = set()
    for task, total in SIZES.items():
        count = 10 if tiny else total//10
        for group, stem in enumerate(stems):
            split = "train" if group < 8 else ("dev" if group == 8 else "test")
            for i in range(count):
                data, answer = example(c, task, stem, group, i, group*count+i)
                # Group by actual surface form, excluding generated slot values.
                text = data.get("request") or data.get("statement") or next(
                    v for v in data.values() if isinstance(v, str))
                if task == "extractor":
                    text = text.removesuffix(json.loads(answer)["value"])
                template = task + ":" + re.sub(r"\d+", "#", text)
                row = dict(task=task, template=template, data=data, answer=answer)
                validate(c, row)
                key = (task, compact(data))
                if key in seen:
                    raise ValueError("duplicate input")
                seen.add(key)
                splits[split].append(row)
    for rows in splits.values():
        random.Random(14).shuffle(rows)
    return splits


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("out", type=Path)
    p.add_argument("--tiny", action="store_true")
    p.add_argument("--api", action="store_true")
    args = p.parse_args()
    c = contract()
    splits = generate(c, args.tiny, paraphrases() if args.api else STEMS)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out/"schema.json").write_text(compact(c))
    for name, rows in splits.items():
        (args.out/(name+".jsonl")).write_text("".join(compact(r)+"\n" for r in rows))
