Claude Sonnet 5.5, claude-sonnet-5-5

# Build: G-13 legs in parallel

STOPs: none.

## Part A (CI VM refugium-ci-linux; Brian's typed go "Do all 3", 2026-11-14)
- Guest before: 16 vCPU (nproc; the memory note says 20 was set, the guest shows 16), 23 GB RAM, 31 GB swap, `/` 678G with 462G free (`/home` and `/var/lib` are the same fs).
- Added refugium-wallet-ci-linux-g13-2 (instance 8) and refugium-wallet-ci-linux-g13-3 (instance 9), labels `g13` only, both online (gh api).
- /var/lib/refugium-g13-build-8 and -9 (runner, 0755); `G13_BUILD_DIR=<dir>` appended to each runner's .env; services restarted. g13-repro.sh reads G13_BUILD_DIR (line 71) so no STOP.
- add-wallet-runner.sh failed first time ("already configured"): rsync -a copies the source's absolute bin/externals symlinks, which point at the source runner dir (with its .runner). Removed the half-made dirs for 8 and 9 (own creations, `rm -r -- exact paths`), fixed the script to re-point both symlinks at the new dir, re-ran.
- Coordinator commit 3690984a (pushed to coordinator): memory entry, script header, script fix.

## Part B
- Branch ci/g13-parallel-legs, head 2889ed21 (g13.yml only): matrix target [linux-portable, windows, linux-nix-native], fail-fast false, G-8 self-test only on linux-nix-native, artifact g13-<target>, job name with target, header and runner comments updated.
- g13-repro.sh single-target check: per-invocation work dir (target/g13 of that runner's checkout), SHA256SUMS and built-path comparison are per run; the linux-portable G-8 branch (:274) runs in the linux-portable leg; the G-8 self-test stays with linux-nix-native. No check is lost. One gap-free note: the SHA256SUMS artifact is now one file per leg.

## Measurement (run 43658000013, all three legs success)
| item | value |
|---|---|
| queue time | 1 s (all three runners idle) |
| linux-portable leg (g13-2) | 22 m 56 s |
| windows leg (g13-3) | 21 m 50 s |
| linux-nix-native leg (g13, incl. G-8 self-test) | 27 m 57 s |
| run wall | 27 m 59 s (00:24:20 to 00:52:21 UTC) |
| baseline serial | 43-70 min |
| peak used RAM | 20.9 GB of 23.4 GB (00:32:15) |
| min available RAM | 3.1 GB (min raw free 212 MB, rest is cache) |
| swap | used up to 6.5 GB (0.6 GB before the run); no OOM (kernel journal: 0 hits for oom/killed process), no failed units |
| CPU (vmstat us+sy) | mean 57 %, peak 99 % |
Samples every 30 s: /scratch/cache/free-g13.txt and /scratch/cache/vm-g13.txt (host). Memory is tight at three concurrent legs (swap used) but nothing died.

Counts: Critical 0, Important 0.
