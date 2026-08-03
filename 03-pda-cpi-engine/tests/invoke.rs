use accounts_runtime::{AccountMeta, Instruction};
use core_primitives::Pubkey;
use pda_cpi_engine::{find_program_address, CpiContext, CpiError, CpiRuntime};

fn caller(
    context: &mut CpiContext<'_>,
    accounts: &[AccountMeta],
    data: &[u8],
) -> Result<(), CpiError> {
    let callee = Pubkey::new_from_array(data[..32].try_into().unwrap());
    let bump = [data[32]];
    let ix = Instruction::new(
        callee,
        vec![AccountMeta::new_readonly(accounts[0].pubkey, true)],
        vec![],
    );
    context.invoke_signed(&ix, &[&[b"vault", &bump]])
}

#[test]
fn registered_program_can_authorize_its_derived_vault() {
    let program = Pubkey::from_seed_label("caller");
    let callee = Pubkey::from_seed_label("callee");
    let (vault, bump) = find_program_address(&[b"vault"], &program).unwrap();
    let mut runtime = CpiRuntime::new();
    runtime.register_program(program, caller);
    runtime.register_program(callee, |_, accounts, _| {
        assert!(accounts[0].is_signer);
        Ok(())
    });
    let mut data = callee.0.to_vec();
    data.push(bump);
    let ix = Instruction::new(program, vec![AccountMeta::new_readonly(vault, false)], data);
    assert!(runtime.execute_instruction(&ix, &[], 5_000).is_ok());
}
