# U10 · Public record intake in Restore

Restore now merges handheld scans, multiline paste and version 1 public kit records using its existing editable fields. The scanner reads the native mr1 and mk1 part headers, checks the original checksum, and refuses mk1 transcription corrections. Repeated parts are idempotent. A conflicting part, digest, set, seat or mint check refuses the whole incoming batch. Existing manual entries, held inputs and job gates are respected.

Complete key plates are compared with the available public card’s policy stubs and seat material. The original seat checks are compared when the wallet’s public keys are available. A partial key group has only its assembly identifier and part positions until enough material arrives. Bare part intake never certifies a physical copy. Restore’s existing Check job remains the verification authority.

Seven dedicated tests passed with real mr1 and mk1 fixtures, including out-of-order scans, a deliberate chunk ID collision, duplicate key and seat-line material, a mismatched original check, busy/read-only refusal, and rejection of private input. The shared Cargo lock already contained mk-codec 0.5.0.
