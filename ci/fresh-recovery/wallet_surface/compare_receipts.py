"""Compare the restored GUI receive/change addresses to the external funding oracle."""
import json
import sys
from pathlib import Path


def addresses(path):
    result = json.loads(Path(path).read_bytes())
    if not (isinstance(result, list) and len(result) == 2 and
            all(isinstance(branch, list) and len(branch) == 2 for branch in result)):
        raise ValueError("expected receive/change and indices 0/1")
    flat = [value for branch in result for value in branch]
    if not all(isinstance(value, str) and value.startswith("bcrt1") for value in flat):
        raise ValueError("invalid regtest address receipt")
    if len(set(flat)) != 4:
        raise ValueError("duplicate address in receipt")
    return result


if __name__ == "__main__":
    if addresses(sys.argv[1]) != addresses(sys.argv[2]):
        raise SystemExit("wrong receive or change address in the restored wallet")
