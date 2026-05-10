extern crate std;

use soroban_sdk::{testutils::Address as _, token, Address, Env, Vec};

use crate::{JobStatus, WorkVaultEscrow, WorkVaultEscrowClient};

#[test]
fn create_and_fund_and_accept_flow() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let client = Address::generate(&env);
    let freelancer = Address::generate(&env);
    let arbiter = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let token_contract = env.register_stellar_asset_contract_v2(token_admin);
    let token_address = token_contract.address();
    let token_admin_client = token::StellarAssetClient::new(&env, &token_address);

    let escrow_id = env.register_contract(None, WorkVaultEscrow);
    let escrow = WorkVaultEscrowClient::new(&env, &escrow_id);

    escrow.init(&admin);

    // Mint funds to client
    token_admin_client.mint(&client, &10_000);

    let amounts = Vec::from_array(&env, [6_000i128, 4_000i128]);
    let dues = Vec::from_array(&env, [1u32, 3u32]);

    let job_id = escrow
        .create_job(
            &client,
            &freelancer,
            &arbiter,
            &token_address,
            &amounts,
            &dues,
            &None,
        );

    escrow.fund_job(&job_id);
    escrow.accept_job(&job_id);

    let job = escrow.job(&job_id);
    assert_eq!(job.status, JobStatus::InProgress);
}
