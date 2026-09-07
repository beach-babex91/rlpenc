//! RLP encoding for nested byte arrays.
//!
//! Byte strings are memoised in a `HashMap` index so repeated payloads
//! inside one list only get encoded once.

use std::collections::HashMap;

/// A single RLP item: either a byte string or a list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

impl Item {
    pub fn bytes(data: impl Into<Vec<u8>>) -> Item {
        Item::Bytes(data.into())
    }

    pub fn list(items: Vec<Item>) -> Item {
        Item::List(items)
    }

    /// Encode with a fresh memo table.
    pub fn encode(&self) -> Vec<u8> {
        Encoder::new().encode(self)
    }
}

/// RLP length prefix: `offset` is 0x80 for strings and 0xc0 for lists.
pub fn prefix(len: usize, offset: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![offset + len as u8];
    }
    let be = len.to_be_bytes();
    let skip = be.iter().take_while(|b| **b == 0).count();
    let body = &be[skip..];
    let mut out = Vec::with_capacity(body.len() + 1);
    out.push(offset + 55 + body.len() as u8);
    out.extend_from_slice(body);
    out
}

fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    let mut out = prefix(data.len(), 0x80);
    out.extend_from_slice(data);
    out
}

fn wrap_list(payload: &[u8]) -> Vec<u8> {
    let mut out = prefix(payload.len(), 0xc0);
    out.extend_from_slice(payload);
    out
}

/// Memoising encoder; the index is keyed by raw byte-string payloads.
pub struct Encoder {
    memo: HashMap<Vec<u8>, Vec<u8>>,
    hits: usize,
    misses: usize,
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder {
    pub fn new() -> Encoder {
        Encoder {
            memo: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn encode(&mut self, item: &Item) -> Vec<u8> {
        match item {
            Item::Bytes(data) => {
                if let Some(hit) = self.memo.get(data) {
                    self.hits += 1;
                    return hit.clone();
                }
                self.misses += 1;
                let out = encode_bytes(data);
                self.memo.insert(data.clone(), out.clone());
                out
            }
            Item::List(items) => {
                let mut payload = Vec::new();
                for child in items {
                    payload.extend_from_slice(&self.encode(child));
                }
                wrap_list(&payload)
            }
        }
    }

    /// `(cache hits, cache misses)` since construction.
    pub fn stats(&self) -> (usize, usize) {
        (self.hits, self.misses)
    }

    pub fn memo_len(&self) -> usize {
        self.memo.len()
    }
}
