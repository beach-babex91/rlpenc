//! Command line front end for the RLP encoder.

use std::env;
use std::process::ExitCode;

use rlpenc::{decode, parse, to_hex, Encoder, Item};

const USAGE: &str = "\
rlpenc - encode nested byte arrays as RLP hex

usage:
  rlpenc 0x01,0x02,0x03        encode a list of byte strings
  rlpenc [0x01,[0x02,0x03]]    nested lists via brackets
  rlpenc --flat 0xdeadbeef     encode one byte string

options:
  --flat     treat the input as a single byte string
  --decode   decode RLP hex back into bracket form
  --stats    report memo hits and misses on stderr
  -h,--help  print this text
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("rlpenc: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut flat, mut decode_mode, mut stats) = (false, false, false);
    let mut input: Option<String> = None;

    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--flat" => flat = true,
            "--decode" => decode_mode = true,
            "--stats" => stats = true,
            other if other.starts_with("--") => return Err(format!("unknown flag {other}")),
            other => {
                if input.replace(other.to_string()).is_some() {
                    return Err("expected one input expression".to_string());
                }
            }
        }
    }

    let input = input.ok_or("missing input expression")?;

    if decode_mode {
        let raw = rlpenc::hexutil::parse_hex(&input)?;
        let item = decode(&raw).map_err(|err| format!("{err:?}"))?;
        println!("{}", render(&item));
        return Ok(());
    }

    let item = if flat {
        Item::Bytes(rlpenc::hexutil::parse_hex(&input)?)
    } else {
        parse(&input)?
    };

    let mut encoder = Encoder::new();
    let encoded = encoder.encode(&item);
    println!("{}", to_hex(&encoded));
    if stats {
        let (hits, misses) = encoder.stats();
        eprintln!("memo hits={hits} misses={misses}");
    }
    Ok(())
}

fn render(item: &Item) -> String {
    match item {
        Item::Bytes(data) => to_hex(data),
        Item::List(items) => {
            let parts: Vec<String> = items.iter().map(render).collect();
            format!("[{}]", parts.join(","))
        }
    }
}
