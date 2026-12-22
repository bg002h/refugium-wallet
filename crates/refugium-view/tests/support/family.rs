//! The published test family of the kits slice 1 spec, section 1.2 (ruling Q11):
//! public signet strings only (card, key plates, seat checks, key records and
//! the card digest). Printed by `mr 0.1.0-alpha.3 (0b3c3bb5)`:
//!
//! ```text
//! mr --network signet create --shapes shapes.txt --height 331300 --time 1797805524 \
//!   --no-other-cards-on-these-paths --role alice=creator:O --role fay=heir:E \
//!   --role bob=cosigner:F --role cara=cosigner:C --role dan=cosigner:J \
//!   --role eve=cosigner:L --role gus=cosigner:B --role hal=heir:H \
//!   --seat-map O,E,F,C,J,L,B,H --keys-file keys.txt --seeds-file seeds/<name>.txt ...
//! ```
//!
//! Each seed is `test_entropy(<letter>, "m13a", 32)`; no seed is in the tests.

/// The public lines, as `mr` printed them.
pub const LINES: [&str; 30] = [
    "mk1qpaq0vpqqsqs464zatr5fyn3lcpue0vssqygrqyqsqygpqyqsqyqgdv8elgunm93ulr0mks7xc4wm8xy63yann5yq0ud54gwn2x8p3fqpxv3 mk1qpaq0vpp8qx8lq2wpd65fa9yt8nkt2qr95kv78hra09gszlwerh8yl2rsfmvr75xyye2r3s45unnu48gpdyws8kggcd49q7l2wqlq8rdl",
    "mk1qpevklzqqsps464za2utqmwg2wcask79gvparlsrej7epqqgsxqgpqqgsxqgpqqgqs6c0na4vlucggjunz5p9pjuevrtujg5ep84rhnex9q9 mk1qpevklzptv22rer5juphpzk3hnf0g6yz8za083gldjhsy3xxeljps25zylx7jz3xjlvkrzfatwz94jhmauqkc0uhzml4sarps27tdf40562g mk1qpevklzz9vsukt0hls2qxmfxkttvyk7",
    "mk1qp6jwwzqqspt3vrdepfmrkzmpkwmlx87q0xtmyyqpzqcpqyqpzpgpqyqpqzrtp70sgknc6lah8de8aepvce8pjmcqshyqktad465vh7vaptx mk1qp6jwwzpnthz7xgmxy0wcwrv4jlw5nzfm86aqqup4zpvpr06jyus7wmful4wtfd7jcky0yzvu6ujshwyq8as7f8rdh2fcdrekflrf7xfdusz mk1qp6jwwzzu2hsu8uhkuzs55wmc",
    "mk1qp546gzqqspt3vrdepfmrkzmd49qhrl7q0xtmyyqpzqcpqyqpzpcpqyqpqzrtp70q84w5k2ap9ca3d52vahpf0tjpp6tqzyqsa4lcdwxyjgv mk1qp546gzp7k4ftgqhh66d7z66qcj7qcuvwz3twqud9lggs0896w9al4caldszx5pakf3jjaze4k8hjwc0pztfcv3mgxjhgeff9q28mn4e3t6g mk1qp546gzzsh8suas6rt8y9pklh",
    "mk1qpsw56zqqspt3vrdepfmrkzmcheaya87q0xtmyyqpzqcpqyqpzzgpqyqpqzrtp70efkcrn9jr8w0qdctkm6m8w5tjz6u5ps33te7fv4nxvrn mk1qpsw56zpza7yw77klhzz55wqp6qhuzpj8vec7qa45szdy7xtqm6zq7tw5kgv9sphxyw0uqqxkt3njtel6s6rkm7lw7p6jkk07x52j45y95n0 mk1qpsw56zz5z9s8g8545acyzdj7",
    "mk1qpcrrtpqqsq48vwctwpn42fplcpue0vssqygrqyqsqygtqyqsqyqgdv8e7szvh8yj6g98cjpppz2u6fu3eshgezny0z97dxphc8cadlmw7k6 mk1qpcrrtppru68cqnjca2wadum809g5dqrtuqmx440u492v6y99fdajs7u5d83xysfhpx80ra552n5sacanqnup3468glrzcq6tapj6dvyv",
    "mk1qpv5ljpqqsq48vwctd9hnktflcpue0vssqygrqyqsqygdqyqsqyqgdv8eukx4wmntcwtlz44hj7rw2fw37wul3ycvn7n5kpv8pqhs6vm44sm mk1qpv5ljpplx2thtyumcwvgvumcjcrhucrdufv7js3sgv8d3qqj47hzpp0mee3ux30egckpdjam4xkvq8a9lpk20ev0vg5yq4ts9aswj7hg",
    "mk1qpxta3pqqsq48vwctwqzf3s0lcpue0vssqygrqyqsqyg0qyqsqyqgdv8eu2nce2vvq2hsdl7qm58yke5nrd7p9rppgakkdl4z8lp0pf0erd4 mk1qpxta3ppkdqrqznp7txc94x2tgxqx8sruk66c46jkx3fc7gwv6vtfkjh85k0apvv448ftpdtwsf5k8r7csmn97c3cvw429heljp6rm2kg",
    "mr1lrhpmpsqz3p9z7g65xyqghj9u34gvgqrzrypnxx9u34gvvqxzry9x8p8u3ffk9l40veqpqggqxs9fdgknhyp7g",
    "mr1lrhpmpsgvzvz3xd9mvqpxw0qp0px8gjf8rc4ps85fqcgqpsfs6pz9qu2fc4ye5hkcqzvu7qrz3qktkahu7qj7q",
    "mr1lrhpmps3qpkwmlxzm22pw8mzl85n579gvpazgvzqqvzvxs3pgr3gn3fr3fn32x2v6t4cqqqllpp9g2pkdxc9a3",
    "mr1lrhpmpslaxd9umqqfnncqv02qdnklestdfg9c7k970f8gur825jrzt08vknvqynrqlk9gvpaz2xuj0yy6mmlsl",
    "mr1lrhpmpsqz3p9z7g65xyqghj9u34gvgqrzrypnxx9u34gvvqxzry9x8p8u3ffk9l40veqpqggqxs9fdgknhyp7g mr1lrhpmpsgvzvz3xd9mvqpxw0qp0px8gjf8rc4ps85fqcgqpsfs6pz9qu2fc4ye5hkcqzvu7qrz3qktkahu7qj7q mr1lrhpmps3qpkwmlxzm22pw8mzl85n579gvpazgvzqqvzvxs3pgr3gn3fr3fn32x2v6t4cqqqllpp9g2pkdxc9a3 mr1lrhpmpslaxd9umqqfnncqv02qdnklestdfg9c7k970f8gur825jrzt08vknvqynrqlk9gvpaz2xuj0yy6mmlsl",
    "13c4b468c0602615:@0=sc:9376-e7c5-4ad6-5b1f-a4a9-9e05-b7e9-f320",
    "13c4b468c0602615:@1=sc:d637-4bef-8f04-7711-7814-3827-f241-ea69",
    "13c4b468c0602615:@2=sc:b05f-7afa-3133-e773-2faa-136b-c056-58ea",
    "13c4b468c0602615:@3=sc:4d0e-d7d0-27f8-75d6-5cb6-6cbc-4b54-9ef6",
    "13c4b468c0602615:@4=sc:9dca-55f0-74ee-e94e-aeae-65c7-0c5e-dea4",
    "13c4b468c0602615:@5=sc:39b5-d811-4996-2c4a-1f3c-0b6f-60be-2a1b",
    "13c4b468c0602615:@6=sc:5cc6-9e59-08c4-d5ed-344c-dcc7-1c8a-53c6",
    "13c4b468c0602615:@7=sc:6662-3b39-77a1-3f3c-582a-cb25-f15d-3cc7",
    "@0=[c7449271/270028'/1'/0']tpubDDZqJpLDgeFK7NGpL1gMDs9BWktk3Kj5rfHgSKZ6PN5A4zd4aLS6KLxikTrTX5C5Q8o2EDWRAGEWkNZusRQZbumz1ethXoYNrxsx9wf6GRK",
    "@1=[c54303d1/270028'/1'/1']tpubDDMjX4f7Neaw4J4wGiuPrpQVXKnYFYcLtMbomxRZt2fkLueHMgrN66jDpJbzbJYkEk2U8uMe3RcLQr7FDr24rWdnuHB6nVE4mUvk114ehiC",
    "@2=[0d9dbf98/270028'/1'/2']tpubDCytpUXawMApMn6CTyFkqrfhgR24YfgzRrChqX4LDAq99PpEEand4c7PMgtWMQVJHLgA48bjBd7qzqAH37SYCKaJXCgXzrChCdmwM7CwZkE",
    "@3=[6d4a0b8f/270028'/1'/3']tpubDC3DV4CeBBemPEMySPQV1YHoLzK5Uymo8bddYfy6fjCqrdbJykCvEQU9LWct6CzKcHdbmTTEJjNyyNBgSR3c2SdvvjLXyuZN4u9L8TkREKf",
    "@4=[c5f3d274/270028'/1'/4']tpubDDWhJLPyXijurrQsDHydmGKw4bfT4MSDqco2ouTYVt759U69H2reqGi6jMvEQgdzCQH98NTjZUCUbSHvfdCfjVycRDvqc7TTqPgffkv2n4q",
    "@5=[833aa921/270028'/1'/5']tpubDDCfwEBioveJLhpJHenjaC1weUeceaYLnGi93mHNRLiukgoBs54YBNC6i5Cbq2cxjCdXaTG2jYyWhY2EMu6wU3XYgs8RNmUhJEg4NSc23pe",
    "@6=[4b79d969/270028'/1'/6']tpubDCMLKeDRw9ZHShhsPogqhtjUPEPaeHPYGjRV9sRKujoBmdLaYGTD4eomNd6hYt8rVf1FEC19Xur47aqR5UR9h376E9acN4NG67o3PLH43hz",
    "@7=[8024c60f/270028'/1'/7']tpubDCBT9Zz8pY3fgwwfxtz7uNG7vHpQJBwd4LwmLjt1JmvzUqqT555L4YMJedpY9DxDPAkmV28mSN6MNH9gY8bQj7cxQzCuD6WfKGzMxWFsiPB",
    "card digest: 6fcdb7f8d5f32c31",
];

/// The same family's card minted without fingerprints (the create command above
/// with `--no-fingerprints`), from the probe of kits chain C's review r1. T-36
/// checks that `mr verify` accepts it with the family's records.
pub const NOFP_CARD: [&str; 3] = [
    "mr1lhr99pqqz3p9z7g65xyq865ter2scsqxyxgrzvghjx4p3sqcgvs5cuylj99xckvyq028qmjg8f0",
    "mr1lhr99pq06hkvsyppqqxpxpgnxjakqqn88szpssqrqnp5zy2pc5n32fnf0dsqyckyl3hur7lwvwv",
    "mr1lhr99pqh8szrqsqrqnp5yg2qu2yu2gu2vu23jnxjawqqq8llaxd9umqqfnncqqn6s2sffm7z20t",
];

/// That card's eight seat checks, seats @0 to @7.
pub const NOFP_CHECKS: [&str; 8] = [
    "97e96af5bf61d688:@0=sc:6af4-ed32-8673-6534-8446-345d-0ccd-88d0",
    "97e96af5bf61d688:@1=sc:7084-5109-5688-a617-6f01-b173-b371-3e7e",
    "97e96af5bf61d688:@2=sc:af26-4214-cf4b-9d67-1015-8821-515c-5373",
    "97e96af5bf61d688:@3=sc:327c-6636-f915-3399-63b9-d0a0-3902-ca0c",
    "97e96af5bf61d688:@4=sc:28fd-1f60-9dae-c480-ca4c-17a4-e544-49ad",
    "97e96af5bf61d688:@5=sc:e565-d57b-faad-de0e-f5ad-9142-4378-b636",
    "97e96af5bf61d688:@6=sc:1e85-1ddd-9278-bdcf-e698-eaf7-f3ff-42df",
    "97e96af5bf61d688:@7=sc:2295-b620-5009-65bb-b73f-a766-f348-07c1",
];
