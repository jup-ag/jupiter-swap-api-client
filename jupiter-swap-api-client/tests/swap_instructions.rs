use jupiter_swap_api_client::swap::{SwapInstructionsResponse, SwapInstructionsResponseInternal};
use serde_json::json;
use solana_instruction::AccountMeta;
use solana_pubkey::pubkey;

#[test]
fn decodes_jupiter_instruction_into_solana_types() {
    let program = pubkey!("11111111111111111111111111111111");
    let wallet = pubkey!("2AQdpHJ2JpcEgPiATUXjQxA8QmafFegfQwSLWSprPicm");
    let response: SwapInstructionsResponseInternal = serde_json::from_value(json!({
        "computeBudgetInstructions": [],
        "setupInstructions": [],
        "swapInstruction": {
            "programId": program.to_string(),
            "accounts": [{
                "pubkey": wallet.to_string(),
                "isSigner": true,
                "isWritable": false
            }],
            "data": "AAH/"
        },
        "otherInstructions": [],
        "addressLookupTableAddresses": [],
        "prioritizationFeeLamports": 0,
        "computeUnitLimit": 200000
    }))
    .unwrap();

    let instruction = SwapInstructionsResponse::from(response).swap_instruction;
    assert_eq!(instruction.program_id, program);
    assert_eq!(
        instruction.accounts,
        [AccountMeta::new_readonly(wallet, true)]
    );
    assert_eq!(instruction.data, [0, 1, 255]);
}
