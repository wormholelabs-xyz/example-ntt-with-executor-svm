declare_program!(executor);
declare_program!(manager);
use anchor_lang::prelude::*;
use executor::{program::Executor, types::RequestForExecutionArgs};
use manager::accounts::NttManagerPeer;

static OUR_CHAIN: u16 = 51;

declare_id!("nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR");

pub mod ext;
use crate::ext::make_ntt_v1_request;

#[program]
pub mod example_ntt_with_executor {

    use super::*;

    pub fn relay_ntt_mesage(
        ctx: Context<RelayNttMessage>,
        args: RelayNttMessageArgs,
    ) -> Result<()> {
        let mut buf = &ctx.accounts.ntt_peer.try_borrow_mut_data()?[..];
        let peer = NttManagerPeer::try_deserialize(&mut buf).unwrap();
        executor::cpi::request_for_execution(
            CpiContext::new(
                ctx.accounts.executor_program.to_account_info(),
                executor::cpi::accounts::RequestForExecution {
                    payer: ctx.accounts.payer.to_account_info(),
                    payee: ctx.accounts.payee.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                },
            ),
            RequestForExecutionArgs {
                amount: args.exec_amount,
                dst_chain: args.recipient_chain,
                dst_addr: peer.address,
                refund_addr: ctx.accounts.payer.key(),
                signed_quote_bytes: args.signed_quote_bytes,
                request_bytes: make_ntt_v1_request(
                    OUR_CHAIN,
                    &ctx.accounts.ntt_program_id.key().to_bytes(),
                    &ctx.accounts.ntt_message.key().to_bytes(),
                ),
                relay_instructions: args.relay_instructions,
            },
        )
    }
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct RelayNttMessageArgs {
    pub recipient_chain: u16,
    pub exec_amount: u64,
    pub signed_quote_bytes: Vec<u8>,
    pub relay_instructions: Vec<u8>,
}

#[derive(Accounts)]
#[instruction(args: RelayNttMessageArgs)]
pub struct RelayNttMessage<'info> {
    #[account(mut)]
    /// Payer will pay the Executor
    pub payer: Signer<'info>,

    #[account(mut)]
    /// CHECK: payee account enforced by the Executor to match the quote.
    pub payee: UncheckedAccount<'info>,

    /// CHECK: there is no security risk to passing the wrong program
    /// it is only used to form the executor request
    pub ntt_program_id: UncheckedAccount<'info>,

    /// CHECK: there is no security risk to passing the wrong peer
    /// it is only used to form the executor request
    pub ntt_peer: UncheckedAccount<'info>,

    /// CHECK: there is no security risk to passing the wrong message
    /// it is only used to form the executor request
    pub ntt_message: UncheckedAccount<'info>,

    pub executor_program: Program<'info, Executor>,

    pub system_program: Program<'info, System>,
}
