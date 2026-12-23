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
    "mr1pn7xyqcqy9zz29u34gvgq305ter2scsqxyxgrxvuter2sccqvyxg2vwz0ezjnvtl27ejqyppqqx48dctttk7uvjc",
    "mr1pn7xyqcyzvz3xd9mvqpxw0qp0px8gjf8rc4ps85ggxzqqvzvxsg3g8zjw9fxd9akqqn88sqc3qqeg6ku59kh0u0v",
    "mr1pn7xyqctvah7v9k55zu0k970f8fu2scr6yyxpqqxpxrggs5pc5fc53c5ec4r9xd96uqqq0ll6v6kzhfhvl8j0tt2",
    "mr1pn7xyqcvhnvqpxw0qp3agpkwmlxpd49qhr6cheayarsva2jgvfduaj6dsqjvvr7c4ps85gemwpyvv80fyjz",
    "mr1pn7xyqcqy9zz29u34gvgq305ter2scsqxyxgrxvuter2sccqvyxg2vwz0ezjnvtl27ejqyppqqx48dctttk7uvjc mr1pn7xyqcyzvz3xd9mvqpxw0qp0px8gjf8rc4ps85ggxzqqvzvxsg3g8zjw9fxd9akqqn88sqc3qqeg6ku59kh0u0v mr1pn7xyqctvah7v9k55zu0k970f8fu2scr6yyxpqqxpxrggs5pc5fc53c5ec4r9xd96uqqq0ll6v6kzhfhvl8j0tt2 mr1pn7xyqcvhnvqpxw0qp3agpkwmlxpd49qhr6cheayarsva2jgvfduaj6dsqjvvr7c4ps85gemwpyvv80fyjz",
    "7158f72c1db9fe83:@0=sc:d659-f605-e02e-1238-b60e-1977-e6fd-9757",
    "7158f72c1db9fe83:@1=sc:8893-c251-4b1c-6084-baef-579f-8a6c-9cbb",
    "7158f72c1db9fe83:@2=sc:d2c5-228d-c273-8ad9-32ff-9ee2-9920-c7a6",
    "7158f72c1db9fe83:@3=sc:e3a8-da7c-9be8-3aca-51cf-a068-321e-c251",
    "7158f72c1db9fe83:@4=sc:7264-b583-ada7-08b3-d40b-63eb-f926-76ad",
    "7158f72c1db9fe83:@5=sc:0ccc-d165-beb2-9ce1-22d2-8962-e303-d2dd",
    "7158f72c1db9fe83:@6=sc:2ae2-785e-d97c-06dd-395f-668f-9634-8afe",
    "7158f72c1db9fe83:@7=sc:1add-610e-665e-ae7c-c8e7-e30a-9552-4030",
    "@0=[c7449271/270028'/1'/0']tpubDDZqJpLDgeFK7NGpL1gMDs9BWktk3Kj5rfHgSKZ6PN5A4zd4aLS6KLxikTrTX5C5Q8o2EDWRAGEWkNZusRQZbumz1ethXoYNrxsx9wf6GRK",
    "@1=[c54303d1/270028'/1'/1']tpubDDMjX4f7Neaw4J4wGiuPrpQVXKnYFYcLtMbomxRZt2fkLueHMgrN66jDpJbzbJYkEk2U8uMe3RcLQr7FDr24rWdnuHB6nVE4mUvk114ehiC",
    "@2=[0d9dbf98/270028'/1'/2']tpubDCytpUXawMApMn6CTyFkqrfhgR24YfgzRrChqX4LDAq99PpEEand4c7PMgtWMQVJHLgA48bjBd7qzqAH37SYCKaJXCgXzrChCdmwM7CwZkE",
    "@3=[6d4a0b8f/270028'/1'/3']tpubDC3DV4CeBBemPEMySPQV1YHoLzK5Uymo8bddYfy6fjCqrdbJykCvEQU9LWct6CzKcHdbmTTEJjNyyNBgSR3c2SdvvjLXyuZN4u9L8TkREKf",
    "@4=[c5f3d274/270028'/1'/4']tpubDDWhJLPyXijurrQsDHydmGKw4bfT4MSDqco2ouTYVt759U69H2reqGi6jMvEQgdzCQH98NTjZUCUbSHvfdCfjVycRDvqc7TTqPgffkv2n4q",
    "@5=[833aa921/270028'/1'/5']tpubDDCfwEBioveJLhpJHenjaC1weUeceaYLnGi93mHNRLiukgoBs54YBNC6i5Cbq2cxjCdXaTG2jYyWhY2EMu6wU3XYgs8RNmUhJEg4NSc23pe",
    "@6=[4b79d969/270028'/1'/6']tpubDCMLKeDRw9ZHShhsPogqhtjUPEPaeHPYGjRV9sRKujoBmdLaYGTD4eomNd6hYt8rVf1FEC19Xur47aqR5UR9h376E9acN4NG67o3PLH43hz",
    "@7=[8024c60f/270028'/1'/7']tpubDCBT9Zz8pY3fgwwfxtz7uNG7vHpQJBwd4LwmLjt1JmvzUqqT555L4YMJedpY9DxDPAkmV28mSN6MNH9gY8bQj7cxQzCuD6WfKGzMxWFsiPB",
    "card digest: 55b66637ab9baa9d",
];

/// The same family's card minted without fingerprints (the create command above
/// with `--no-fingerprints`), from the probe of kits chain C's review r1. T-36
/// checks that `mr verify` accepts it with the family's records.
pub const NOFP_CARD: [&str; 3] = [
    "mr1pclcmqsqy9zz29u34gvgq0kghjx4p3qqvgvsxy630yd2rrqpssepf3cfly22d30u3aglzqaxeuqxp",
    "mr1pclcmqs9tmxgqyppqqxpxpgnxjakqqn88sqsvyqqcycdq3zsw9yu2jv6tmvqpxwvga4gvxe4nwvl4",
    "mr1pclcmqstqppsgqpsfs6zy9qw9zw9yw9xw9gefnfwhqqqrll7nxj7dsqyeeuqqyk3q57tuze4u8",
];

/// That card's eight seat checks, seats @0 to @7.
pub const NOFP_CHECKS: [&str; 8] = [
    "5c08e12b1c3a1768:@0=sc:d414-98f4-f2b7-acfa-f20a-ea57-5c0b-36eb",
    "5c08e12b1c3a1768:@1=sc:a4bd-280a-968c-1330-e54d-15dc-fc07-5d4a",
    "5c08e12b1c3a1768:@2=sc:4832-8d91-c6cc-007d-13e1-74d2-ecb7-fb5d",
    "5c08e12b1c3a1768:@3=sc:c967-4477-172f-15ba-d7df-8a9d-ce57-3158",
    "5c08e12b1c3a1768:@4=sc:7aa8-866c-8bbc-69d6-4adc-ad82-33ff-8543",
    "5c08e12b1c3a1768:@5=sc:84d4-2775-385c-6dc9-269b-8e14-60b6-59c9",
    "5c08e12b1c3a1768:@6=sc:8f1f-a5b4-a291-0823-1d93-2be6-64e9-cafc",
    "5c08e12b1c3a1768:@7=sc:a541-640f-9d14-ba22-c572-6449-fecf-4dc9",
];
