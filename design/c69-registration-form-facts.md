# Create 6-9 phase C0: the registration file form, fact-checked

Run 2026-11-21 by Claude Sonnet 5.5 (claude-sonnet-5-5), before any file is written (C9-20 item 3). Sources read:
Coldcard Edge at 825ab7d7837f6466012b37155d99b0009a9d9033 (checkout /scratch/code/fw-src/fw-edge, `git rev-parse HEAD`
equals that sha), and mnemonic-refugium at 2c67cebf (`git show 2c67cebf:...`).

1. The file form. `shared/wallet.py` `from_file(config, name, bip388=True)` (L541-547) reads `config["name"]`,
   `config["desc_template"]` and `config["keys_info"]`. So the file is a JSON object with exactly those three keys.
   Result: the form {"name": <NAME>, "desc_template": ..., "keys_info": [...]} is right.
2. The multipath form. `from_bip388_wallet_policy` (wallet.py L513-518) calls `bip388_validate_policy` (desc_utils.py
   L593) then `desc_template.replace("/<0;1>/*", "/**")` before parsing; descriptor.py L207 and desc_utils.py L590
   convert the same way in both directions. mr-codec's cards use the use site `/<0;1>/*` (card.rs L729, error.rs L4016).
   Result: the `/<0;1>/*` form of `api::member_policy`'s desc_template is the form the signer reads; Refugium writes
   mr's strings as they are, with no conversion.
3. The name rule. `from_descriptor_obj` (wallet.py L521-523): `to_ascii_printable(name)` and
   `1 <= len(name) <= MAX_NAME_LEN`, `MAX_NAME_LEN = 30` (wallet.py L29). `<set id first 8>-r<k>e<e>s0` is ASCII
   printable and 8 + 2 + digits(k) + digits(e) + 2 characters; the spec's 30-character limit holds for k < 1000 and
   e < 10^9 (an epoch is a small number).
4. Unique names. wallet.py L607-613 (`find_duplicates`): a second wallet of the same name is refused ("All wallets MUST
   have unique names"), which T-CE-23's third case names.
5. mr's own form. `api::member_policy` returns `RegistrationPolicy { desc_template: String, keys_info: Vec<String> }`
   (mnemonic-refugium crates/mr-codec/src/app/member.rs L27-35, 2c67cebf): the `policy template: ` line's text and the
   `policy key @<i>: ` lines' texts, `@0` first, from `Bip388Policy::for_registration` (render.rs L405), which refuses a
   disputed seat or a policy with no counted seat.
Not checked here: a real Coldcard's import (no device); the file's acceptance is the holder's report (T-CE-21, T-CE-22).
