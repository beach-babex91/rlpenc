# rlpenc

RLP encoding for nested byte arrays, std only. Ethereum's wire format without
pulling in a client library.

## what it does

- encodes byte strings and nested lists per the RLP spec
- single bytes under 0x80 encode to themselves
- payloads over 55 bytes use the length-of-length form
- hex tokens take an optional `0x`, odd digit counts are left padded
- brackets nest: `[0x01,[0x02,0x03]]`
- repeated payloads are memoised in a HashMap index

## usage

```
$ cargo run --quiet -- 0x01,0x02,0x03
0xc3010203

$ cargo run --quiet -- --flat 0xdeadbeef
0x84deadbeef

$ cargo run --quiet -- --decode 0xc88363617483646f67
[0x636174,0x646f67]
```

`--stats` reports memo hits and misses on stderr. Exit code 1 is bad input,
0 is a written payload.

## caveats

- no whitespace inside brackets
- odd length hex is padded, not rejected
- decoding rejects non-canonical single byte prefixes
- list payloads are rebuilt in memory, no streaming

## tests

```
cargo test
```

source: https://github.com/beach-babex91/rlpenc
