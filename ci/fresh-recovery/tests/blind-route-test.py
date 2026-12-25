"""Network-free controls for blind discovery and continuation in a fresh process."""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "wallet_surface"))
import kit_spend as kit


class StopProbe(Exception):
    pass


class BlindRoute(unittest.TestCase):
    def test_only_an_actionable_continuation_starts_the_second_window(self):
        prefix = "a scan that finds nothing is not proof of absence\n"
        line = "To search the next index window: mr export SAME_ARGUMENTS --next 1"
        for instruction in (line, "", line.replace("--next 1", "--next 2"), line + " extra"):
            with (
                self.subTest(instruction=instruction),
                patch.object(kit, "kit_inputs", return_value=([], "")) as inputs,
                patch.object(kit, "rpc", return_value={"blocks": 1, "mediantime": 1}),
                patch.object(kit, "scan_window", return_value=([], [])),
                patch.object(kit, "run", side_effect=[
                    SimpleNamespace(stdout=prefix + instruction + "\n"), StopProbe
                ]) as run,
            ):
                if instruction == line:
                    with self.assertRaises(StopProbe):
                        kit.discover()
                    first, second = [c.args[0] for c in run.call_args_list]
                    self.assertNotIn("--next", first)
                    self.assertEqual(second, first + ["--next", "1"])
                else:
                    with self.assertRaisesRegex(RuntimeError, "no actionable continuation"):
                        kit.discover()
                    self.assertEqual(run.call_count, 1)
                inputs.assert_called_once_with(kit.PEOPLE[1])

    def test_fresh_discovery_mounts_only_the_heirs_kits_and_chain_copy(self):
        phases = []

        def phase(args, **kwargs):
            phases.append(args[-1])
            mounts = {args[i + 2]: (flag, Path(args[i + 1]))
                      for i, flag in enumerate(args) if flag in ("--bind", "--ro-bind")}
            if args[-1] == "fund-blind":
                for part in ("blocks", "chainstate"):
                    (mounts["/node"][1] / "regtest" / part).mkdir(parents=True)
                return
            self.assertEqual(args[-1], "discover")
            self.assertEqual(mounts["/node"][1].name, "discovery-node")
            for target, suffix in (("/kit", "-kit.txt"), ("/public-kit", "-public-kit.txt")):
                self.assertEqual(mounts[target], ("--ro-bind", work / (kit.PEOPLE[1] + suffix)))
            self.assertEqual({k for k in mounts if not k.startswith("/tools/") and k not in ("/usr", "/lib64")},
                             {"/node", "/kit", "/public-kit", "/out"})
            raise StopProbe

        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            for binary in ("bitcoind", "bitcoin-cli"):
                (work / binary).touch()
            record = "\n".join(f"record @{i}=[x]tpub{i+1}" for i in range(2))
            (work / "refugium-result-test.json").write_text(json.dumps({"core": {"handback": record}}))
            env = dict(CORE_BIN=tmp, MS=__file__, MR=__file__, MNEMONIC=__file__)
            with patch.dict(kit.os.environ, env), patch.object(kit.subprocess, "run", phase):
                with self.assertRaises(StopProbe):
                    kit.orchestrate(work)
            self.assertEqual(phases, ["fund-blind", "discover"])


if __name__ == "__main__":
    unittest.main()
