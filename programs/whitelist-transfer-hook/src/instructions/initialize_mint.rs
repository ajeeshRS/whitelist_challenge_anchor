use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

#[derive(Accounts)]
pub struct InitializeMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer=payer,
        mint::decimals = 9,
        mint::authority = mint_authority,
        mint::token_program =token_program,
        extensions::transfer_hook::authority = mint_authority,
        extensions::transfer_hook::program_id = crate::ID
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    /// CHECK: Mint authority
    pub mint_authority: UncheckedAccount<'info>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeMint<'info> {
    pub fn initialize_mint(&mut self) -> Result<()> {
        msg!("Mint created : {}", self.mint.key());
        Ok(())
    }
}



