use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod hello {
    use super::*;

    /// Creates a per-user `Counter` PDA. Idempotent thanks to
    /// `init_if_needed` — calling it twice for the same user is
    /// a no-op.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.owner = ctx.accounts.user.key();
        counter.greetings = 0;
        msg!("counter initialized for {}", counter.owner);
        Ok(())
    }

    /// Logs a greeting and increments the counter. The name is
    /// capped at 32 bytes to bound logging cost.
    pub fn say_hello(ctx: Context<SayHello>, name: String) -> Result<()> {
        require!(name.len() <= 32, HelloError::NameTooLong);

        let counter = &mut ctx.accounts.counter;
        counter.greetings = counter
            .greetings
            .checked_add(1)
            .ok_or(HelloError::Overflow)?;

        msg!("Hello, {}! (greeting #{})", name, counter.greetings);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + Counter::SIZE,
        seeds = [b"counter", user.key().as_ref()],
        bump,
    )]
    pub counter: Account<'info, Counter>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SayHello<'info> {
    #[account(
        mut,
        seeds = [b"counter", user.key().as_ref()],
        bump,
        has_one = owner @ HelloError::WrongOwner,
    )]
    pub counter: Account<'info, Counter>,

    /// CHECK: only used for has_one constraint check.
    pub owner: UncheckedAccount<'info>,

    pub user: Signer<'info>,
}

#[account]
pub struct Counter {
    pub owner: Pubkey,
    pub greetings: u64,
}

impl Counter {
    pub const SIZE: usize = 32 + 8;
}

#[error_code]
pub enum HelloError {
    #[msg("name must be 32 bytes or fewer")]
    NameTooLong,
    #[msg("counter overflow")]
    Overflow,
    #[msg("counter does not belong to this user")]
    WrongOwner,
}
