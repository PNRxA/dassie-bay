//! Signing in. The bay speaks first (`Greeting`), and the game answers with `ClientMsg::Hello`.
//!
//! A player is an Ed25519 key pair. The secret half never leaves their computer: the game signs the bay's
//! random challenge together with the bay's id, so what one bay hears is of no use at any other, and
//! nothing can be used twice. Saves are filed under the public half.
//!
//! Anybody can claim a bay's id, visit that bay at the same time, and pass its challenge on. So the answer also says
//! which way the player came: the code they typed, or `DIRECT`. The bay checks that against its own code, and somebody in the
//! middle has another one. For addresses there is no such proof. There the game remembers the id it met at each
//! address and asks the player when something does not fit (`dassie-client`, `known.rs`).
use crate::{PROTOCOL_VERSION, content_fingerprint};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// The first bytes of a greeting, and the version right after them, stay the same in every version of the game.
const HAIL: &[u8] = b"dassie-bay\n";
const DOMAIN: &[u8] = b"dassie-bay sign-in\0";
/// In place of a code, for those who came without. No code looks like it.
pub const DIRECT: &str = "direct";

/// Fresh random bytes from the system.
pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0; N];
    getrandom::fill(&mut b).expect("the system has random numbers");
    b
}
pub fn to_hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
pub fn from_hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != N * 2 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let mut b = [0; N];
    for (i, b) in b.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?; }
    Some(b)
}

pub type BayId = [u8; 16];
pub type PublicKey = [u8; 32];

/// The bay's first words.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Greeting {
    /// `PROTOCOL_VERSION`. Must stay first.
    pub version: u32,
    /// The version players know, such as "0.1.0".
    pub game: String,
    /// `content_fingerprint()`: maps and items must be the same on both sides.
    pub content: [u8; 16],
    /// Used once.
    pub challenge: [u8; 32],
    /// Stays with the save file for good.
    pub bay: BayId,
}

/// Why two builds cannot play together, in words for the player.
#[derive(Clone, Debug, PartialEq)]
pub enum Mismatch { NotABay, Older, Newer, Content { theirs: String } }

impl Greeting {
    pub fn new(bay: BayId) -> Greeting {
        Greeting { version: PROTOCOL_VERSION, game: env!("CARGO_PKG_VERSION").into(), content: content_fingerprint(), challenge: random(), bay }
    }
    pub fn encode(&self) -> Vec<u8> { [HAIL, &crate::encode(self)].concat() }
    /// Reads a greeting this build can answer.
    pub fn decode(b: &[u8]) -> Result<Greeting, Mismatch> {
        let rest = b.strip_prefix(HAIL).ok_or(Mismatch::NotABay)?;
        let (version, _) = postcard::take_from_bytes::<u32>(rest).map_err(|_| Mismatch::NotABay)?;
        if version != PROTOCOL_VERSION { return Err(if version < PROTOCOL_VERSION { Mismatch::Older } else { Mismatch::Newer }); }
        let g: Greeting = crate::decode(rest).map_err(|_| Mismatch::NotABay)?;
        if g.content != content_fingerprint() { return Err(Mismatch::Content { theirs: g.game }); }
        Ok(g)
    }
}

/// All of a fixed length but the last.
fn signed_words(challenge: &[u8; 32], bay: &BayId, way: &str) -> Vec<u8> { [DOMAIN, &PROTOCOL_VERSION.to_le_bytes(), challenge, bay, way.as_bytes()].concat() }

/// A player's key pair.
#[derive(Clone)]
pub struct Identity(SigningKey);

impl std::fmt::Debug for Identity { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Identity({})", to_hex(&self.public())) } }

impl Identity {
    pub fn generate() -> Identity { Identity::from_secret(random()) }
    pub fn from_secret(secret: [u8; 32]) -> Identity { Identity(SigningKey::from_bytes(&secret)) }
    /// The secret half, for the player's own disk only.
    pub fn secret(&self) -> [u8; 32] { self.0.to_bytes() }
    pub fn public(&self) -> PublicKey { self.0.verifying_key().to_bytes() }
    /// `way`: the code the player came with, in the one way codes are written, or `DIRECT`.
    pub fn answer(&self, g: &Greeting, way: &str) -> Vec<u8> { self.0.sign(&signed_words(&g.challenge, &g.bay, way)).to_bytes().to_vec() }
}

/// Did the owner of `key` answer this very greeting, having come this `way`? That is for the bay to know, never for the
/// visitor to say.
pub fn verify(key: &PublicKey, signature: &[u8], challenge: &[u8; 32], bay: &BayId, way: &str) -> bool {
    let (Ok(key), Ok(signature)) = (VerifyingKey::from_bytes(key), Signature::from_slice(signature)) else { return false };
    key.verify_strict(&signed_words(challenge, bay, way), &signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_good_for_one_question_at_one_bay() {
        let me = Identity::from_secret([7; 32]);
        let g = Greeting::new([1; 16]);
        let s = me.answer(&g, DIRECT);
        assert!(verify(&me.public(), &s, &g.challenge, &g.bay, DIRECT));
        assert!(!verify(&me.public(), &s, &Greeting::new(g.bay).challenge, &g.bay, DIRECT), "another challenge");
        assert!(!verify(&me.public(), &s, &g.challenge, &[2; 16], DIRECT), "passed on to another bay");
        assert!(!verify(&me.public(), &s, &g.challenge, &g.bay, "7K3M-QX9D"), "came directly, passed on to a bay with a code");
        let by_code = me.answer(&g, "7K3M-QX9D");
        assert!(verify(&me.public(), &by_code, &g.challenge, &g.bay, "7K3M-QX9D"));
        assert!(!verify(&me.public(), &by_code, &g.challenge, &g.bay, "7K3M-QX9E") && !verify(&me.public(), &by_code, &g.challenge, &g.bay, DIRECT));
        assert!(!verify(&Identity::generate().public(), &s, &g.challenge, &g.bay, DIRECT), "somebody else's key");
        assert!(!verify(&me.public(), &s[..63], &g.challenge, &g.bay, DIRECT) && !verify(&[0; 32], &[0; 64], &g.challenge, &g.bay, DIRECT));
        assert!(!s.windows(8).any(|w| me.secret().windows(8).any(|v| v == w)));
        assert_eq!(from_hex::<32>(&to_hex(&me.secret())), Some([7; 32]));
        assert_eq!((from_hex::<2>("zz00"), from_hex::<2>("00"), from_hex::<1>("é")), (None, None, None));
    }

    #[test]
    fn other_builds_are_told_apart() {
        let g = Greeting::new([1; 16]);
        assert_eq!(Greeting::decode(&g.encode()), Ok(g.clone()));
        assert_eq!(Greeting::decode(b"HTTP/1.1"), Err(Mismatch::NotABay));
        // The rest of another version's greeting may look like anything.
        assert_eq!(Greeting::decode(&[HAIL, &[PROTOCOL_VERSION as u8 + 1, 9]].concat()), Err(Mismatch::Newer));
        assert_eq!(Greeting::decode(&[HAIL, &[1]].concat()), Err(Mismatch::Older));
        let other = Greeting { content: [0; 16], game: "9.9".into(), ..g };
        assert_eq!(Greeting::decode(&other.encode()), Err(Mismatch::Content { theirs: "9.9".into() }));
    }
}
