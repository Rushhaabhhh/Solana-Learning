use core_primitives::Pubkey;

pub fn is_trusted_program(expected: Pubkey, invoked: Pubkey, executable: bool) -> bool {
    invoked == expected && executable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_program_identity_and_executable_metadata() {
        let program = Pubkey::from_seed_label("configured program");
        assert!(is_trusted_program(program, program, true));
        assert!(!is_trusted_program(program, program, false));
        assert!(!is_trusted_program(
            program,
            Pubkey::from_seed_label("other"),
            true
        ));
    }
}
