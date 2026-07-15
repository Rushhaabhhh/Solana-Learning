//! Minimal Borsh (Binary Object Representation Serializer for Hashing) codec used across Solana & Anchor.
//!
//! Layout rules:
//! - Little-endian integers (`u8`, `u16`, `u32`, `u64`, `u128`, `i64`)
//! - `bool`: `0u8` or `1u8`
//! - `Option<T>`: `0u8` (`None`) or `1u8` followed by `T` (`Some`)
//! - `String` / `Vec<T>`: `u32` little-endian length prefix followed by elements

use crate::Pubkey;

#[derive(Debug, PartialEq, Eq)]
pub enum BorshError {
    UnexpectedEof,
    InvalidBool(u8),
    InvalidOptionTag(u8),
    InvalidUtf8,
}

pub trait BorshSerialize {
    fn serialize_into(&self, out: &mut Vec<u8>);

    fn to_borsh_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        self.serialize_into(&mut buf);
        buf
    }
}

pub trait BorshDeserialize: Sized {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError>;

    fn from_borsh_bytes(mut bytes: &[u8]) -> Result<Self, BorshError> {
        Self::deserialize_from(&mut bytes)
    }
}

fn take_bytes<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8], BorshError> {
    if input.len() < n {
        return Err(BorshError::UnexpectedEof);
    }
    let (head, tail) = input.split_at(n);
    *input = tail;
    Ok(head)
}

impl BorshSerialize for u8 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }
}
impl BorshDeserialize for u8 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(take_bytes(input, 1)?[0])
    }
}

impl BorshSerialize for u16 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl BorshDeserialize for u16 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u16::from_le_bytes(
            take_bytes(input, 2)?.try_into().unwrap(),
        ))
    }
}

impl BorshSerialize for u32 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl BorshDeserialize for u32 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u32::from_le_bytes(
            take_bytes(input, 4)?.try_into().unwrap(),
        ))
    }
}

impl BorshSerialize for u64 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl BorshDeserialize for u64 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u64::from_le_bytes(
            take_bytes(input, 8)?.try_into().unwrap(),
        ))
    }
}

impl BorshSerialize for i64 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl BorshDeserialize for i64 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(i64::from_le_bytes(
            take_bytes(input, 8)?.try_into().unwrap(),
        ))
    }
}

impl BorshSerialize for u128 {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl BorshDeserialize for u128 {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u128::from_le_bytes(
            take_bytes(input, 16)?.try_into().unwrap(),
        ))
    }
}

impl BorshSerialize for Vec<u8> {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        (self.len() as u32).serialize_into(out);
        out.extend_from_slice(self);
    }
}
impl BorshDeserialize for Vec<u8> {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        let len = u32::deserialize_from(input)? as usize;
        Ok(take_bytes(input, len)?.to_vec())
    }
}

impl BorshSerialize for bool {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
}
impl BorshDeserialize for bool {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize_from(input)? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(BorshError::InvalidBool(other)),
        }
    }
}

impl BorshSerialize for Pubkey {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.0);
    }
}
impl BorshDeserialize for Pubkey {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        let mut arr = [0u8; 32];
        arr.copy_from_slice(take_bytes(input, 32)?);
        Ok(Pubkey(arr))
    }
}

impl BorshSerialize for String {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        (self.len() as u32).serialize_into(out);
        out.extend_from_slice(self.as_bytes());
    }
}
impl BorshDeserialize for String {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        let len = u32::deserialize_from(input)? as usize;
        let raw = take_bytes(input, len)?;
        String::from_utf8(raw.to_vec()).map_err(|_| BorshError::InvalidUtf8)
    }
}

impl<T: BorshSerialize> BorshSerialize for Option<T> {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        match self {
            None => out.push(0),
            Some(v) => {
                out.push(1);
                v.serialize_into(out);
            }
        }
    }
}
impl<T: BorshDeserialize> BorshDeserialize for Option<T> {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize_from(input)? {
            0 => Ok(None),
            1 => Ok(Some(T::deserialize_from(input)?)),
            other => Err(BorshError::InvalidOptionTag(other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_primitives_strings_pubkeys_and_options() {
        let pk = Pubkey::from_seed_label("alice");
        let mut buf = Vec::new();
        42u64.serialize_into(&mut buf);
        true.serialize_into(&mut buf);
        pk.serialize_into(&mut buf);
        String::from("solana").serialize_into(&mut buf);
        Some(99u16).serialize_into(&mut buf);
        None::<u16>.serialize_into(&mut buf);

        let mut slice = buf.as_slice();
        assert_eq!(u64::deserialize_from(&mut slice).unwrap(), 42);
        assert!(bool::deserialize_from(&mut slice).unwrap());
        assert_eq!(Pubkey::deserialize_from(&mut slice).unwrap(), pk);
        assert_eq!(String::deserialize_from(&mut slice).unwrap(), "solana");
        assert_eq!(
            Option::<u16>::deserialize_from(&mut slice).unwrap(),
            Some(99)
        );
        assert_eq!(Option::<u16>::deserialize_from(&mut slice).unwrap(), None);
        assert!(slice.is_empty());
    }
}
