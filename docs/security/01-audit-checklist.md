# Solana program audit checklist

For each instruction, record its authorized caller, expected account roles, state changes,
and balance invariants. Verify them with local fixtures and test that rejected operations
leave the previous state intact.

| Review area | Validation to verify |
| --- | --- |
| Signers | Require runtime-confirmed signatures for each role that grants authority. |
| Owners | Compare the account owner with the expected program before decoding. |
| Account types | Require the expected discriminator, supported version, and bounded data length. |
| CPI targets | Match invoked program IDs against the instruction's trusted dependencies. |
| PDA identity | Derive the expected address and canonical bump using the official SDK. |
| Arithmetic | Use checked operations and document the rounding direction for every conversion. |
| Account lifecycle | Verify close destinations, zero state, and balance conservation. |
| Writable roles | Require distinct keys wherever roles represent separate state changes. |
| Initialization | Verify permitted state transitions and the authority recorded at initialization. |
| Token configuration | Verify mint identity, decimals, authorities, and supported extensions. |
| Price inputs | Check the feed identity, freshness, confidence interval, and units. |
| Transaction limits | Check deadlines, bounded input sizes, and compute requirements. |

Run the [Track 07 exercises](../../07-security-auditing/) alongside
the instruction's ordinary success cases. Use the deployed framework's account
constraints as the source of truth for program-specific semantics.
