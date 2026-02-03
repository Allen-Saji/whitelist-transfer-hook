use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, sysvar};
use anchor_spl::token_interface::{
    TokenInterface,
    spl_token_2022::{
        extension::{
            ExtensionType,
            transfer_hook::instruction as transfer_hook_ix,
        },
        instruction as token_instruction,
    },
};

use crate::ID;

#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// The mint account to be created.
    /// We manually create the account with the correct size that includes
    /// the TransferHook extension space, then initialize the extension,
    /// then initialize the mint.
    /// CHECK: We validate this is a fresh account by creating it via SystemProgram
    #[account(mut)]
    pub mint: Signer<'info>,

    /// CHECK: Rent sysvar — required by initialize_mint instruction
    #[account(address = sysvar::rent::ID)]
    pub rent: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> CreateMint<'info> {
    pub fn create_mint(&mut self, decimals: u8) -> Result<()> {
        // Step 1: Calculate the space needed for a mint with the TransferHook extension
        let extensions = &[ExtensionType::TransferHook];
        let mint_len = ExtensionType::try_calculate_account_len::<
            anchor_spl::token_interface::spl_token_2022::state::Mint,
        >(extensions)
        .unwrap();

        let lamports = Rent::get()?.minimum_balance(mint_len);

        msg!("Mint size: {} bytes, rent: {} lamports", mint_len, lamports);

        // Step 2: Create the account with enough space for mint + extension
        invoke(
            &anchor_lang::solana_program::system_instruction::create_account(
                &self.payer.key(),
                &self.mint.key(),
                lamports,
                mint_len as u64,
                &self.token_program.key(),
            ),
            &[
                self.payer.to_account_info(),
                self.mint.to_account_info(),
                self.system_program.to_account_info(),
            ],
        )?;

        // Step 3: Initialize the TransferHook extension on the mint
        // This sets our program as the transfer hook program for this mint
        invoke(
            &transfer_hook_ix::initialize(
                &self.token_program.key(),
                &self.mint.key(),
                Some(self.payer.key()),    // hook authority
                Some(ID),                  // our program as the transfer hook program
            )?,
            &[self.mint.to_account_info()],
        )?;

        // Step 4: Initialize the mint itself
        // initialize_mint requires: [mint, rent_sysvar]
        invoke(
            &token_instruction::initialize_mint(
                &self.token_program.key(),
                &self.mint.key(),
                &self.payer.key(),  // mint authority
                None,               // no freeze authority
                decimals,
            )?,
            &[
                self.mint.to_account_info(),
                self.rent.to_account_info(),
            ],
        )?;

        msg!(
            "Mint created: {} with transfer hook program: {}",
            self.mint.key(),
            ID
        );

        Ok(())
    }
}