use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta,
    seeds::Seed,
    state::ExtraAccountMetaList,
};

/// Initializes the ExtraAccountMetaList for a given mint.
///
/// This tells the Token-2022 program which extra accounts are needed
/// when the transfer hook fires. In our case, we need the per-user
/// whitelist PDA derived from the source token owner.
#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: ExtraAccountMetaList PDA — validated by seeds
    #[account(
        init,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
        space = ExtraAccountMetaList::size_of(
            InitializeExtraAccountMetaList::extra_account_metas()?.len()
        ).unwrap(),
        payer = payer,
    )]
    pub extra_account_meta_list: AccountInfo<'info>,

    pub mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeExtraAccountMetaList<'info> {
    /// Define the extra accounts needed by the transfer hook.
    ///
    /// We need the per-user WhitelistEntry PDA derived from the source token owner.
    /// Using `ExtraAccountMeta::new_with_seeds` so the PDA is resolved dynamically
    /// at transfer time based on the actual source token owner (account index 3 in
    /// the standard transfer hook account layout).
    ///
    /// Transfer hook account layout:
    ///   0 - source token account
    ///   1 - mint
    ///   2 - destination token account
    ///   3 - owner/authority
    ///   4 - extra account meta list
    ///   ... extra accounts start here
    pub fn extra_account_metas() -> Result<Vec<ExtraAccountMeta>> {
        Ok(vec![
            // WhitelistEntry PDA: seeds = ["whitelist", owner_pubkey]
            // The owner is at index 3 in the transfer hook accounts
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"whitelist".to_vec(),
                    },
                    Seed::AccountKey { index: 3 }, // owner/authority account
                ],
                false, // is_signer
                false, // is_writable
            ).unwrap(),
        ])
    }
}