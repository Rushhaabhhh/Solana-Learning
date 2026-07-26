//! Canonical Solana PDA derivation delegates curve and hash checks to the official SDK.
use core_primitives::Pubkey;
use solana_pubkey::Pubkey as SdkPubkey;

pub const MAX_SEED_LEN: usize = solana_pubkey::MAX_SEED_LEN;
pub const MAX_SEEDS: usize = solana_pubkey::MAX_SEEDS;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdaError {
    MaxSeedLengthExceeded,
    TooManySeeds,
    InvalidSeedsPointOnCurve,
    UnableToFindValidBump,
    NonCanonicalBump { provided: u8, canonical: u8 },
    AddressMismatch { expected: Pubkey, derived: Pubkey },
}

fn validate_seeds(seeds: &[&[u8]], max_count: usize) -> Result<(), PdaError> {
    if seeds.len() > max_count {
        return Err(PdaError::TooManySeeds);
    }
    if seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
        return Err(PdaError::MaxSeedLengthExceeded);
    }
    Ok(())
}

pub fn create_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Result<Pubkey, PdaError> {
    validate_seeds(seeds, MAX_SEEDS)?;
    let sdk_id = SdkPubkey::new_from_array(program_id.to_bytes());
    SdkPubkey::create_program_address(seeds, &sdk_id)
        .map(|key| Pubkey::new_from_array(key.to_bytes()))
        .map_err(|_| PdaError::InvalidSeedsPointOnCurve)
}

pub fn find_program_address(
    seeds: &[&[u8]],
    program_id: &Pubkey,
) -> Result<(Pubkey, u8), PdaError> {
    validate_seeds(seeds, MAX_SEEDS - 1)?;
    let sdk_id = SdkPubkey::new_from_array(program_id.to_bytes());
    SdkPubkey::try_find_program_address(seeds, &sdk_id)
        .map(|(key, bump)| (Pubkey::new_from_array(key.to_bytes()), bump))
        .ok_or(PdaError::UnableToFindValidBump)
}

pub fn verify_canonical_pda(
    expected: &Pubkey,
    seeds: &[&[u8]],
    provided_bump: u8,
    program_id: &Pubkey,
) -> Result<(), PdaError> {
    let (derived, canonical) = find_program_address(seeds, program_id)?;
    if provided_bump != canonical {
        return Err(PdaError::NonCanonicalBump {
            provided: provided_bump,
            canonical,
        });
    }
    if *expected != derived {
        return Err(PdaError::AddressMismatch {
            expected: *expected,
            derived,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_derivation_matches_sdk_and_validates_seed_length() {
        let id = Pubkey::from_seed_label("learning");
        let seeds = [b"vault".as_slice()];
        let expected = SdkPubkey::find_program_address(&seeds, &SdkPubkey::new_from_array(id.0));
        let (address, bump) = find_program_address(&seeds, &id).unwrap();
        assert_eq!((address.0, bump), (expected.0.to_bytes(), expected.1));
        verify_canonical_pda(&address, &seeds, bump, &id).unwrap();
        assert_eq!(
            find_program_address(&[&[0; 33]], &id),
            Err(PdaError::MaxSeedLengthExceeded)
        );
    }
}
