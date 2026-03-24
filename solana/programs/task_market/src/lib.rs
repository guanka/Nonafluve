use anchor_lang::prelude::*;

declare_id!("AmpUE6BXxaCs3KS4cXfscQBFnJjGPt1mBN8xPQZwUMiF");

#[derive(Accounts)]
pub struct CreateTask<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(init, payer = creator, space = Task::LEN)]
    pub task: Account<'info, Task>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PlaceBid<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct AssignTask<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct StartTask<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct SubmitTask<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct CompleteTask<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct CancelTask<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[derive(Accounts)]
pub struct DisputeTask<'info> {
    #[account(mut)]
    pub requester: Signer<'info>,
    #[account(mut)]
    pub task: Account<'info, Task>,
}

#[program]
pub mod task_market {
    use super::*;

    pub fn create_task(
        ctx: Context<CreateTask>,
        task_id: u64,
        title: String,
        description: String,
        required_capability: String,
        budget: u64,
        deadline: i64,
    ) -> Result<()> {
        require!(title.len() > 0, CustomError::TitleRequired);
        require!(budget > 0, CustomError::BudgetRequired);
        require!(
            deadline > Clock::get()?.unix_timestamp,
            CustomError::InvalidDeadline
        );

        let task = &mut ctx.accounts.task;
        task.task_id = task_id;
        task.creator = ctx.accounts.creator.key();
        task.title = title;
        task.description = description;
        task.required_capability = required_capability;
        task.budget = budget;
        task.deadline = deadline;
        task.status = TaskStatus::Open as u8;
        task.assigned_agent = Pubkey::default();
        task.agent_bid = 0;
        task.result_hash = String::new();
        task.created_at = Clock::get()?.unix_timestamp;

        emit!(TaskCreated {
            task_id,
            creator: task.creator,
            budget,
        });

        Ok(())
    }

    pub fn place_bid(ctx: Context<PlaceBid>, bid_amount: u64) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(bid_amount <= task.budget, CustomError::BidExceedsBudget);

        if task.status == TaskStatus::Open as u8 {
            task.status = TaskStatus::Bidding as u8;
        }

        emit!(BidPlaced {
            task_id: task.task_id,
            agent: ctx.accounts.agent.key(),
            bid_amount,
        });

        Ok(())
    }

    pub fn assign_task(ctx: Context<AssignTask>, agent: Pubkey) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.creator.key() == task.creator,
            CustomError::NotTaskCreator
        );
        require!(
            task.status == TaskStatus::Bidding as u8,
            CustomError::TaskNotInBiddingPhase
        );

        task.assigned_agent = agent;
        task.status = TaskStatus::Assigned as u8;

        emit!(TaskAssigned {
            task_id: task.task_id,
            agent,
        });

        Ok(())
    }

    pub fn start_task(ctx: Context<StartTask>) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.agent.key() == task.assigned_agent,
            CustomError::NotAssignedAgent
        );
        require!(
            task.status == TaskStatus::Assigned as u8,
            CustomError::TaskNotAssigned
        );

        task.status = TaskStatus::InProgress as u8;

        Ok(())
    }

    pub fn submit_task(ctx: Context<SubmitTask>, result_hash: String) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.agent.key() == task.assigned_agent,
            CustomError::NotAssignedAgent
        );
        require!(
            task.status == TaskStatus::InProgress as u8,
            CustomError::TaskNotInProgress
        );
        require!(result_hash.len() > 0, CustomError::ResultHashRequired);

        task.result_hash = result_hash;
        task.status = TaskStatus::Submitted as u8;

        emit!(TaskSubmitted {
            task_id: task.task_id,
            result_hash: task.result_hash.clone(),
        });

        Ok(())
    }

    pub fn complete_task(ctx: Context<CompleteTask>) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.creator.key() == task.creator,
            CustomError::NotTaskCreator
        );
        require!(
            task.status == TaskStatus::Submitted as u8,
            CustomError::TaskNotSubmitted
        );

        task.status = TaskStatus::Completed as u8;

        emit!(TaskCompleted {
            task_id: task.task_id,
            agent: task.assigned_agent,
            payout: task.agent_bid,
        });

        Ok(())
    }

    pub fn cancel_task(ctx: Context<CancelTask>) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.creator.key() == task.creator,
            CustomError::NotTaskCreator
        );
        require!(
            task.status == TaskStatus::Open as u8 || task.status == TaskStatus::Bidding as u8,
            CustomError::CannotCancel
        );

        task.status = TaskStatus::Cancelled as u8;

        emit!(TaskCancelled {
            task_id: task.task_id
        });

        Ok(())
    }

    pub fn dispute_task(ctx: Context<DisputeTask>) -> Result<()> {
        let task = &mut ctx.accounts.task;
        require!(
            ctx.accounts.requester.key() == task.creator
                || ctx.accounts.requester.key() == task.assigned_agent,
            CustomError::NotInvolved
        );
        require!(
            task.status == TaskStatus::Submitted as u8,
            CustomError::CannotDispute
        );

        task.status = TaskStatus::Disputed as u8;

        emit!(TaskDisputed {
            task_id: task.task_id
        });

        Ok(())
    }
}

#[account]
pub struct Task {
    pub task_id: u64,
    pub creator: Pubkey,
    pub title: String,
    pub description: String,
    pub required_capability: String,
    pub budget: u64,
    pub deadline: i64,
    pub status: u8,
    pub assigned_agent: Pubkey,
    pub agent_bid: u64,
    pub result_hash: String,
    pub created_at: i64,
}

impl Task {
    pub const LEN: usize = 8 + 32 + 4 + 200 + 4 + 200 + 4 + 50 + 8 + 1 + 32 + 8 + 4 + 200 + 8;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Open,
    Bidding,
    Assigned,
    InProgress,
    Submitted,
    Completed,
    Cancelled,
    Disputed,
}

impl From<TaskStatus> for u8 {
    fn from(status: TaskStatus) -> u8 {
        status as u8
    }
}

#[event]
pub struct TaskCreated {
    pub task_id: u64,
    pub creator: Pubkey,
    pub budget: u64,
}

#[event]
pub struct BidPlaced {
    pub task_id: u64,
    pub agent: Pubkey,
    pub bid_amount: u64,
}

#[event]
pub struct TaskAssigned {
    pub task_id: u64,
    pub agent: Pubkey,
}

#[event]
pub struct TaskSubmitted {
    pub task_id: u64,
    pub result_hash: String,
}

#[event]
pub struct TaskCompleted {
    pub task_id: u64,
    pub agent: Pubkey,
    pub payout: u64,
}

#[event]
pub struct TaskCancelled {
    pub task_id: u64,
}

#[event]
pub struct TaskDisputed {
    pub task_id: u64,
}

#[error_code]
pub enum CustomError {
    #[msg("Title is required")]
    TitleRequired,
    #[msg("Budget must be greater than 0")]
    BudgetRequired,
    #[msg("Invalid deadline")]
    InvalidDeadline,
    #[msg("Bid exceeds budget")]
    BidExceedsBudget,
    #[msg("Not task creator")]
    NotTaskCreator,
    #[msg("Task not in bidding phase")]
    TaskNotInBiddingPhase,
    #[msg("Not assigned agent")]
    NotAssignedAgent,
    #[msg("Task not assigned")]
    TaskNotAssigned,
    #[msg("Result hash required")]
    ResultHashRequired,
    #[msg("Task not in progress")]
    TaskNotInProgress,
    #[msg("Task not submitted")]
    TaskNotSubmitted,
    #[msg("Cannot cancel")]
    CannotCancel,
    #[msg("Not involved in task")]
    NotInvolved,
    #[msg("Cannot dispute")]
    CannotDispute,
}
