#![no_std]
//! InkEscrow: escrow for AI content bounties + pay-per-article unlock.
//! Editor locks native XLM (via SAC) against a brief hash; author submits a
//! draft hash; editor may request changes (max 2 rounds) or approve release.
//! After release, readers unlock the piece; revenue splits author/editor.
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address,
    BytesN, Env,
};

#[contracttype]
#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    Open,
    Submitted,
    ChangesRequested,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone)]
pub struct Bounty {
    pub editor: Address,
    pub author: Option<Address>,
    pub amount: i128,
    pub deadline: u64,
    pub author_bps: u32, // share of unlock revenue to author, rest to editor
    pub brief_hash: BytesN<32>,
    pub draft_hash: Option<BytesN<32>>,
    pub word_count: u32,
    pub revisions: u32,
    pub unlock_price: i128,
    pub status: Status,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Token,
    NextId,
    Bounty(u64),
    Unlocked(u64, Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
    NotFound = 2,
    BadAmount = 3,
    BadBps = 4,
    BadState = 5,
    TooManyRevisions = 6,
    NotExpired = 7,
    Expired = 8,
    AlreadyUnlocked = 9,
}

#[contractevent]
pub struct BountyCreated {
    #[topic]
    pub id: u64,
    pub editor: Address,
    pub amount: i128,
}
#[contractevent]
pub struct DraftSubmitted {
    #[topic]
    pub id: u64,
    pub author: Address,
    pub word_count: u32,
}
#[contractevent]
pub struct ChangesRequested {
    #[topic]
    pub id: u64,
    pub revisions: u32,
}
#[contractevent]
pub struct Released {
    #[topic]
    pub id: u64,
    pub author: Address,
    pub amount: i128,
}
#[contractevent]
pub struct Refunded {
    #[topic]
    pub id: u64,
    pub amount: i128,
}
#[contractevent]
pub struct Unlocked {
    #[topic]
    pub id: u64,
    pub reader: Address,
    pub price: i128,
}

#[contract]
pub struct InkEscrow;

#[contractimpl]
impl InkEscrow {
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::NextId, &0u64);
    }

    fn token(env: &Env) -> Result<token::Client<'_>, Error> {
        let addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NotInitialized)?;
        Ok(token::Client::new(env, &addr))
    }

    fn load(env: &Env, id: u64) -> Result<Bounty, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Bounty(id))
            .ok_or(Error::NotFound)
    }

    fn save(env: &Env, id: u64, b: &Bounty) {
        env.storage().persistent().set(&DataKey::Bounty(id), b);
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Bounty(id), 120 * 17280, 180 * 17280);
        env.storage().instance().extend_ttl(120 * 17280, 180 * 17280);
    }

    /// Editor locks `amount` (stroops) against a brief. Returns bounty id.
    pub fn create_bounty(
        env: Env,
        editor: Address,
        amount: i128,
        deadline: u64,
        author_bps: u32,
        brief_hash: BytesN<32>,
    ) -> Result<u64, Error> {
        editor.require_auth();
        if amount <= 0 {
            return Err(Error::BadAmount);
        }
        if author_bps > 10_000 {
            return Err(Error::BadBps);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::Expired);
        }
        Self::token(&env)?.transfer(&editor, &env.current_contract_address(), &amount);
        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        let b = Bounty {
            editor: editor.clone(),
            author: None,
            amount,
            deadline,
            author_bps,
            brief_hash,
            draft_hash: None,
            word_count: 0,
            revisions: 0,
            unlock_price: 0,
            status: Status::Open,
        };
        Self::save(&env, id, &b);
        BountyCreated { id, editor, amount }.publish(&env);
        Ok(id)
    }

    pub fn submit(
        env: Env,
        id: u64,
        author: Address,
        draft_hash: BytesN<32>,
        word_count: u32,
    ) -> Result<(), Error> {
        author.require_auth();
        let mut b = Self::load(&env, id)?;
        if b.status != Status::Open && b.status != Status::ChangesRequested {
            return Err(Error::BadState);
        }
        if env.ledger().timestamp() > b.deadline {
            return Err(Error::Expired);
        }
        // Once an author claims the bounty, only they may resubmit revisions.
        if let Some(existing) = &b.author {
            if existing != &author {
                return Err(Error::BadState);
            }
        }
        b.author = Some(author.clone());
        b.draft_hash = Some(draft_hash);
        b.word_count = word_count;
        b.status = Status::Submitted;
        Self::save(&env, id, &b);
        DraftSubmitted { id, author, word_count }.publish(&env);
        Ok(())
    }

    pub fn request_changes(env: Env, id: u64) -> Result<(), Error> {
        let mut b = Self::load(&env, id)?;
        b.editor.require_auth();
        if b.status != Status::Submitted {
            return Err(Error::BadState);
        }
        if b.revisions >= 2 {
            return Err(Error::TooManyRevisions);
        }
        b.revisions += 1;
        b.status = Status::ChangesRequested;
        let revisions = b.revisions;
        Self::save(&env, id, &b);
        ChangesRequested { id, revisions }.publish(&env);
        Ok(())
    }

    /// Approve draft: pay author, set reader unlock price.
    pub fn approve_release(env: Env, id: u64, unlock_price: i128) -> Result<(), Error> {
        let mut b = Self::load(&env, id)?;
        b.editor.require_auth();
        if b.status != Status::Submitted {
            return Err(Error::BadState);
        }
        if unlock_price < 0 {
            return Err(Error::BadAmount);
        }
        let author = b.author.clone().ok_or(Error::BadState)?;
        b.status = Status::Released;
        b.unlock_price = unlock_price;
        let amount = b.amount;
        Self::save(&env, id, &b);
        Self::token(&env)?.transfer(&env.current_contract_address(), &author, &amount);
        Released { id, author, amount }.publish(&env);
        Ok(())
    }

    pub fn refund_expired(env: Env, id: u64) -> Result<(), Error> {
        let mut b = Self::load(&env, id)?;
        b.editor.require_auth();
        if b.status == Status::Released || b.status == Status::Refunded {
            return Err(Error::BadState);
        }
        if env.ledger().timestamp() <= b.deadline {
            return Err(Error::NotExpired);
        }
        b.status = Status::Refunded;
        let amount = b.amount;
        let editor = b.editor.clone();
        Self::save(&env, id, &b);
        Self::token(&env)?.transfer(&env.current_contract_address(), &editor, &amount);
        Refunded { id, amount }.publish(&env);
        Ok(())
    }

    /// Reader pays unlock_price, split author/editor by author_bps.
    pub fn unlock(env: Env, id: u64, reader: Address) -> Result<(), Error> {
        reader.require_auth();
        let b = Self::load(&env, id)?;
        if b.status != Status::Released {
            return Err(Error::BadState);
        }
        let key = DataKey::Unlocked(id, reader.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyUnlocked);
        }
        let price = b.unlock_price;
        if price > 0 {
            let author = b.author.clone().ok_or(Error::BadState)?;
            let author_share = price * b.author_bps as i128 / 10_000;
            let editor_share = price - author_share;
            let tok = Self::token(&env)?;
            if author_share > 0 {
                tok.transfer(&reader, &author, &author_share);
            }
            if editor_share > 0 {
                tok.transfer(&reader, &b.editor, &editor_share);
            }
        }
        env.storage().persistent().set(&key, &true);
        Unlocked { id, reader, price }.publish(&env);
        Ok(())
    }

    pub fn get_bounty(env: Env, id: u64) -> Result<Bounty, Error> {
        Self::load(&env, id)
    }

    pub fn has_unlocked(env: Env, id: u64, reader: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Unlocked(id, reader))
    }
}

mod test;
