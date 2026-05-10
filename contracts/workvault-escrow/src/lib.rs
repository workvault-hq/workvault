#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env, Map,
    Symbol, Vec,
};

const DAY_LEDGERS: u32 = 17_280; // ~5s ledgers
const DEFAULT_PLATFORM_FEE_BPS: u32 = 250; // 2.5%

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotFound = 1,
    NotAuthorized = 2,
    InvalidState = 3,
    InvalidInput = 4,
    AlreadyExists = 5,
    Overflow = 6,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobStatus {
    Open,
    Funded,
    InProgress,
    Completed,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DisputeStatus {
    None,
    Open,
    Resolved,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MilestoneStatus {
    Pending,
    Submitted,
    Approved,
    Disputed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub amount: i128,
    pub due_ledger: u32,
    pub status: MilestoneStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    pub id: u64,
    pub client: Address,
    pub freelancer: Address,
    pub arbiter: Address,
    pub token: Address,
    pub status: JobStatus,
    pub dispute: DisputeStatus,
    pub platform_fee_bps: u32,
    pub total_amount: i128,
    pub released_amount: i128,
    pub milestones: Vec<Milestone>,
}

#[contracttype]
enum DataKey {
    Admin,
    NextJobId,
    Job(u64),
}

fn read_admin(env: &Env) -> Address {
    env.storage()
        .instance()
        .get::<_, Address>(&DataKey::Admin)
        .unwrap()
}

fn bump(env: &Env) {
    env.storage().instance().extend_ttl(7 * DAY_LEDGERS, 30 * DAY_LEDGERS);
}

fn read_next_job_id(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get::<_, u64>(&DataKey::NextJobId)
        .unwrap_or(1)
}

fn write_next_job_id(env: &Env, next: u64) {
    env.storage().instance().set(&DataKey::NextJobId, &next);
}

fn read_job(env: &Env, id: u64) -> Result<Job, Error> {
    env.storage()
        .instance()
        .get::<_, Job>(&DataKey::Job(id))
        .ok_or(Error::NotFound)
}

fn write_job(env: &Env, job: &Job) {
    env.storage().instance().set(&DataKey::Job(job.id), job);
}

fn require_eq_address(a: &Address, b: &Address) -> Result<(), Error> {
    if a != b {
        return Err(Error::NotAuthorized);
    }
    Ok(())
}

fn safe_add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::Overflow)
}

fn safe_sub(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_sub(b).ok_or(Error::Overflow)
}

fn fee_amount(amount: i128, fee_bps: u32) -> Result<i128, Error> {
    if amount < 0 {
        return Err(Error::InvalidInput);
    }
    let bps: i128 = fee_bps as i128;
    amount
        .checked_mul(bps)
        .and_then(|x| x.checked_div(10_000))
        .ok_or(Error::Overflow)
}

fn emit(env: &Env, event: Symbol, job_id: u64, extra: Map<Symbol, i128>) {
    env.events().publish((symbol_short!("work"), event, job_id), extra);
}

#[contract]
pub struct WorkVaultEscrow;

#[contractimpl]
impl WorkVaultEscrow {
    pub fn init(env: Env, admin: Address) -> Result<(), Error> {
        if env
            .storage()
            .instance()
            .has(&DataKey::Admin)
        {
            return Err(Error::AlreadyExists);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextJobId, &1u64);
        bump(&env);
        Ok(())
    }

    pub fn admin(env: Env) -> Address {
        bump(&env);
        read_admin(&env)
    }

    pub fn create_job(
        env: Env,
        client: Address,
        freelancer: Address,
        arbiter: Address,
        token: Address,
        milestone_amounts: Vec<i128>,
        milestone_due_days: Vec<u32>,
        platform_fee_bps: Option<u32>,
    ) -> Result<u64, Error> {
        bump(&env);
        client.require_auth();

        if milestone_amounts.len() == 0 || milestone_amounts.len() != milestone_due_days.len() {
            return Err(Error::InvalidInput);
        }

        let fee_bps = platform_fee_bps.unwrap_or(DEFAULT_PLATFORM_FEE_BPS);
        if fee_bps > 1_000 {
            // cap at 10% to avoid accidents
            return Err(Error::InvalidInput);
        }

        let id = read_next_job_id(&env);
        write_next_job_id(&env, id.checked_add(1).ok_or(Error::Overflow)?);

        let mut milestones: Vec<Milestone> = Vec::new(&env);
        let mut total: i128 = 0;

        for i in 0..milestone_amounts.len() {
            let amt = milestone_amounts.get(i).unwrap();
            if amt <= 0 {
                return Err(Error::InvalidInput);
            }
            total = safe_add(total, amt)?;

            let days = milestone_due_days.get(i).unwrap();
            let due = env
                .ledger()
                .sequence()
                .checked_add(days.saturating_mul(DAY_LEDGERS))
                .ok_or(Error::Overflow)?;

            milestones.push_back(Milestone {
                amount: amt,
                due_ledger: due,
                status: MilestoneStatus::Pending,
            });
        }

        let job = Job {
            id,
            client,
            freelancer,
            arbiter,
            token,
            status: JobStatus::Open,
            dispute: DisputeStatus::None,
            platform_fee_bps: fee_bps,
            total_amount: total,
            released_amount: 0,
            milestones,
        };

        write_job(&env, &job);

        let mut extra = Map::<Symbol, i128>::new(&env);
        extra.set(symbol_short!("total"), total);
        emit(&env, symbol_short!("created"), id, extra);

        Ok(id)
    }

    pub fn fund_job(env: Env, job_id: u64) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;

        job.client.require_auth();
        if job.status != JobStatus::Open {
            return Err(Error::InvalidState);
        }

        // Transfer full amount from client to contract.
        let token_client = token::Client::new(&env, &job.token);
        token_client.transfer(&job.client, &env.current_contract_address(), &job.total_amount);

        job.status = JobStatus::Funded;
        write_job(&env, &job);

        let mut extra = Map::<Symbol, i128>::new(&env);
        extra.set(symbol_short!("amount"), job.total_amount);
        emit(&env, symbol_short!("funded"), job_id, extra);

        Ok(())
    }

    pub fn accept_job(env: Env, job_id: u64) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;

        job.freelancer.require_auth();
        if job.status != JobStatus::Funded {
            return Err(Error::InvalidState);
        }
        job.status = JobStatus::InProgress;
        write_job(&env, &job);

        emit(&env, symbol_short!("accepted"), job_id, Map::new(&env));
        Ok(())
    }

    pub fn submit_milestone(env: Env, job_id: u64, index: u32) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;
        job.freelancer.require_auth();
        if job.status != JobStatus::InProgress {
            return Err(Error::InvalidState);
        }
        if index >= job.milestones.len() {
            return Err(Error::InvalidInput);
        }

        let mut m = job.milestones.get(index).unwrap();
        if m.status != MilestoneStatus::Pending {
            return Err(Error::InvalidState);
        }
        m.status = MilestoneStatus::Submitted;
        job.milestones.set(index, m);
        write_job(&env, &job);

        emit(&env, symbol_short!("submitted"), job_id, Map::new(&env));
        Ok(())
    }

    pub fn approve_milestone(env: Env, job_id: u64, index: u32) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;
        job.client.require_auth();
        if job.status != JobStatus::InProgress {
            return Err(Error::InvalidState);
        }
        if index >= job.milestones.len() {
            return Err(Error::InvalidInput);
        }

        let mut m = job.milestones.get(index).unwrap();
        if m.status != MilestoneStatus::Submitted {
            return Err(Error::InvalidState);
        }

        let fee = fee_amount(m.amount, job.platform_fee_bps)?;
        let payout = safe_sub(m.amount, fee)?;

        let token_client = token::Client::new(&env, &job.token);
        token_client.transfer(&env.current_contract_address(), &job.freelancer, &payout);
        token_client.transfer(
            &env.current_contract_address(),
            &read_admin(&env),
            &fee,
        );

        job.released_amount = safe_add(job.released_amount, m.amount)?;
        m.status = MilestoneStatus::Approved;
        job.milestones.set(index, m);

        if job.released_amount == job.total_amount {
            job.status = JobStatus::Completed;
        }

        write_job(&env, &job);

        let mut extra = Map::<Symbol, i128>::new(&env);
        extra.set(symbol_short!("fee"), fee);
        extra.set(symbol_short!("paid"), payout);
        emit(&env, symbol_short!("released"), job_id, extra);

        Ok(())
    }

    pub fn open_dispute(env: Env, job_id: u64, index: u32, opener: Address) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;
        if job.status != JobStatus::InProgress {
            return Err(Error::InvalidState);
        }
        if index >= job.milestones.len() {
            return Err(Error::InvalidInput);
        }

        // Either party can open.
        opener.require_auth();
        if opener != job.client && opener != job.freelancer {
            return Err(Error::NotAuthorized);
        }

        if job.dispute == DisputeStatus::Open {
            return Err(Error::InvalidState);
        }

        let mut m = job.milestones.get(index).unwrap();
        if m.status == MilestoneStatus::Approved {
            return Err(Error::InvalidState);
        }

        job.dispute = DisputeStatus::Open;
        m.status = MilestoneStatus::Disputed;
        job.milestones.set(index, m);
        write_job(&env, &job);

        emit(&env, symbol_short!("dispute"), job_id, Map::new(&env));
        Ok(())
    }

    pub fn resolve_dispute(
        env: Env,
        job_id: u64,
        index: u32,
        release_to_freelancer: bool,
    ) -> Result<(), Error> {
        bump(&env);
        let mut job = read_job(&env, job_id)?;
        job.arbiter.require_auth();

        if job.dispute != DisputeStatus::Open || job.status != JobStatus::InProgress {
            return Err(Error::InvalidState);
        }
        if index >= job.milestones.len() {
            return Err(Error::InvalidInput);
        }

        let mut m = job.milestones.get(index).unwrap();
        if m.status != MilestoneStatus::Disputed {
            return Err(Error::InvalidState);
        }

        let token_client = token::Client::new(&env, &job.token);
        if release_to_freelancer {
            let fee = fee_amount(m.amount, job.platform_fee_bps)?;
            let payout = safe_sub(m.amount, fee)?;
            token_client.transfer(&env.current_contract_address(), &job.freelancer, &payout);
            token_client.transfer(
                &env.current_contract_address(),
                &read_admin(&env),
                &fee,
            );
            job.released_amount = safe_add(job.released_amount, m.amount)?;
        } else {
            token_client.transfer(&env.current_contract_address(), &job.client, &m.amount);
        }

        m.status = MilestoneStatus::Approved;
        job.milestones.set(index, m);
        job.dispute = DisputeStatus::Resolved;

        if job.released_amount == job.total_amount {
            job.status = JobStatus::Completed;
        }

        write_job(&env, &job);

        emit(&env, symbol_short!("resolved"), job_id, Map::new(&env));
        Ok(())
    }

    pub fn job(env: Env, job_id: u64) -> Result<Job, Error> {
        bump(&env);
        read_job(&env, job_id)
    }
}

#[cfg(test)]
mod test;
