//! Makes signing keys for update information, signs it and checks it.
//! `scripts/release-update.py` uses it, see U05 and U11 in
//! `specs/015-group-auto-update/contracts/interfaces.md`.
//!
//! The private key is only ever read from standard input, and only `keygen`
//! prints one.

use std::{
    io::{self, Read},
    process::ExitCode,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use clap::{CommandFactory, Parser, Subcommand, error::ErrorKind};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use roamkey::update::feed::{Feed, SIGNED_PREFIX, TrustedKey};
use serde_json::{Value, json};

#[derive(Parser)]
#[command(name = "update_feed")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make a key pair.
    Keygen,
    /// Show the public half of the private key on standard input.
    Public,
    /// Sign: the first line of standard input is the private key, everything
    /// after it is signed as it is.
    Sign,
    /// Check signed information on standard input the way RoamKey does.
    Verify {
        /// A public key to accept, as 64 hex digits.
        #[arg(long = "key", required = true)]
        keys: Vec<String>,
        /// Refuse information with a smaller sequence number.
        #[arg(long, default_value_t = 0)]
        seen: u64,
    },
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) if e.kind() == ErrorKind::DisplayHelp => e.exit(),
        Err(e) => {
            // clap's message would repeat the arguments, and one of them could
            // be a private key given by mistake.
            eprintln!("wrong arguments: {}", e.kind());
            eprintln!("{}", Cli::command().render_usage());
            return ExitCode::from(2);
        }
    };
    match run(cli.command) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<Value, String> {
    match command {
        Command::Keygen => {
            let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                .map_err(|_| "no random numbers available")?;
            let private = BASE64_STANDARD.encode(document);
            let public = public_key(&key_pair(&private)?)?;
            Ok(json!({
                "private": private,
                "public": to_hex(&public.public),
                "id": public.id,
            }))
        }
        Command::Public => {
            let public = public_key(&key_pair(&read_input()?)?)?;
            Ok(json!({ "public": to_hex(&public.public), "id": public.id }))
        }
        Command::Sign => {
            let input = read_input()?;
            let (private, payload) = input
                .split_once('\n')
                .ok_or("nothing to sign after the private key")?;
            let pair = key_pair(private)?;
            let signature = pair.sign(&[SIGNED_PREFIX, payload.as_bytes()].concat());
            Ok(json!({
                "format": 1,
                "payload": payload,
                "signatures": [{
                    "key": public_key(&pair)?.id,
                    "signature": BASE64_STANDARD.encode(signature),
                }],
            }))
        }
        Command::Verify { keys, seen } => {
            let keys = keys
                .iter()
                .map(|key| TrustedKey::from_hex(key))
                .collect::<Option<Vec<_>>>()
                .ok_or("a public key is 64 hex digits")?;
            let feed = Feed::open(&read_input()?, &keys, seen).map_err(|e| e.to_string())?;
            let releases: Vec<_> = feed.releases.iter().map(|r| r.version).collect();
            Ok(json!({
                "sequence": feed.sequence,
                "releases": releases,
                "withdrawn": feed.withdrawn,
            }))
        }
    }
}

fn read_input() -> Result<String, String> {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| format!("cannot read standard input: {e}"))?;
    Ok(input)
}

fn key_pair(private: &str) -> Result<Ed25519KeyPair, String> {
    BASE64_STANDARD
        .decode(private.trim())
        .ok()
        .and_then(|pkcs8| Ed25519KeyPair::from_pkcs8(&pkcs8).ok())
        .ok_or_else(|| "the private key is not usable".to_owned())
}

fn public_key(pair: &Ed25519KeyPair) -> Result<TrustedKey, String> {
    TrustedKey::from_hex(&to_hex(pair.public_key().as_ref()))
        .ok_or_else(|| "the public key is not usable".to_owned())
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
