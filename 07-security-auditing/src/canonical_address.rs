use core_primitives::Pubkey;
use pda_cpi_engine::{verify_canonical_pda, PdaError};

pub fn verify_vault_address(
    vault: &Pubkey,
    authority: &Pubkey,
    bump: u8,
    program: &Pubkey,
) -> Result<(), PdaError> {
    verify_canonical_pda(vault, &[b"vault", &authority.0], bump, program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pda_cpi_engine::find_program_address;

    #[test]
    fn validates_expected_address_and_bump_metadata() {
        let program = Pubkey::from_seed_label("program");
        let authority = Pubkey::from_seed_label("authority");
        let (vault, bump) = find_program_address(&[b"vault", &authority.0], &program).unwrap();
        assert!(verify_vault_address(&vault, &authority, bump, &program).is_ok());
        assert!(verify_vault_address(&vault, &authority, bump.wrapping_add(1), &program).is_err());
    }
}
