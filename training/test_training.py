import unittest
from gen_dataset import generate, validate, contract
from eval_model import score


class Acceptance(unittest.TestCase):
    def test_redirect_drops_key(self):
        import urllib.request
        from unittest.mock import patch
        from gen_dataset import paraphrases
        with patch.dict("os.environ", OPENAI_API_KEY="fixture"), patch(
                "urllib.request.urlopen", side_effect=OSError) as send:
            with self.assertRaises(OSError):
                paraphrases()
        req = send.call_args.args[0]
        self.assertTrue(req.has_header("Authorization"))
        redirected = urllib.request.HTTPRedirectHandler().redirect_request(
            req, None, 302, "", {}, "https://other.invalid/")
        self.assertFalse(redirected.has_header("Authorization"))

    def test_data(self):
        data = generate(contract())
        self.assertEqual([len(s) for s in data.values()], [18400, 2300, 2300])
        seen = set()
        for rows in data.values():
            templates = {r["template"] for r in rows}
            self.assertTrue(seen.isdisjoint(templates))
            seen.update(templates)
            reader = [r for r in rows if r["task"] == "reader"]
            self.assertEqual(sum(r["answer"] == "NOT_FOUND" for r in reader), len(reader)*3//10)
        row = next(r for r in rows if r["task"] == "router")
        with self.assertRaises(ValueError):
            validate(contract(), dict(row, answer='{"tool":"chat","args":{"extra":1}}'))

    def test_gates(self):
        rows = generate(contract(), tiny=True)["test"]
        gold = [r["answer"] for r in rows]
        self.assertTrue(score(rows, gold, 1, contract())["passed"])
        self.assertFalse(score(rows, gold, 0, contract())["passed"])
        self.assertFalse(score(rows, ["bad"]*len(rows), 1, contract())["passed"])

    def test_manifest_rejects_changed_weights(self):
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from gen_dataset import compact, digest
        from manifest import package

        with TemporaryDirectory() as tmp:
            run = Path(tmp)
            files = {}
            for name in ("adapter.gguf", "base-q4.gguf", "merged-q4.gguf"):
                (run/name).write_bytes(b"fixture")
                files[name] = digest(run/name)
            (run/"run.json").write_text(compact(dict(task="multi", tiny=True,
                base="fixture", hashes={"train.jsonl":"fixture"})))
            (run/"test.json").write_text(compact(dict(split="test", files=files, passed=False)))
            package(run, run/"models", "first")
            with self.assertRaises(FileExistsError):
                package(run, run/"models", "first")
            (run/"adapter.gguf").write_bytes(b"changed")
            with self.assertRaises(ValueError):
                package(run, run/"models", "second")
            self.assertFalse((run/"models/multi/second").exists())
