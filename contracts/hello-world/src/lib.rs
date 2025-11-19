#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol, Vec,
};

// Expense structure to track shared bills
#[contracttype]
#[derive(Clone)]
pub struct Expense {
    pub expense_id: u64,
    pub title: String,
    pub total_amount: i64,
    pub paid_by: Address,
    pub created_at: u64,
    pub num_members: u32,
    pub amount_per_person: i64,
    pub is_settled: bool,
}

// Member payment record
#[contracttype]
pub enum PaymentRecord {
    Payment(u64, Address), // (expense_id, member_address)
}

// Expense mapping
#[contracttype]
pub enum ExpenseBook {
    Expense(u64),
}

// Expense statistics
#[contracttype]
#[derive(Clone)]
pub struct ExpenseStats {
    pub total_expenses: u64,
    pub total_amount_split: i64,
    pub active_expenses: u64,
    pub settled_expenses: u64,
}

// Counter for expense IDs
const EXPENSE_COUNT: Symbol = symbol_short!("E_COUNT");

// For referencing the ExpenseStats struct
const ALL_EXPENSES: Symbol = symbol_short!("ALL_EXP");

#[contract]
pub struct SharedBillContract;

#[contractimpl]
impl SharedBillContract {
    // Function 1: Create a new shared expense
    pub fn create_expense(
        env: Env,
        paid_by: Address,
        title: String,
        total_amount: i64,
        num_members: u32,
    ) -> u64 {
        // Require authentication
        paid_by.require_auth();

        // Validate inputs
        if total_amount <= 0 {
            log!(&env, "Amount must be positive");
            panic!("Invalid amount!");
        }

        if num_members == 0 {
            log!(&env, "Number of members must be greater than 0");
            panic!("Invalid number of members!");
        }

        // Get and increment expense counter
        let mut count: u64 = env.storage().instance().get(&EXPENSE_COUNT).unwrap_or(0);
        count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Calculate amount per person
        let amount_per_person = total_amount / (num_members as i64);

        // Create new expense
        let expense = Expense {
            expense_id: count,
            title,
            total_amount,
            paid_by: paid_by.clone(),
            created_at: timestamp,
            num_members,
            amount_per_person,
            is_settled: false,
        };

        // Update statistics
        let mut stats = Self::get_expense_stats(env.clone());
        stats.total_expenses += 1;
        stats.total_amount_split += total_amount;
        stats.active_expenses += 1;

        // Store expense and statistics
        env.storage()
            .instance()
            .set(&ExpenseBook::Expense(count), &expense);
        env.storage().instance().set(&EXPENSE_COUNT, &count);
        env.storage().instance().set(&ALL_EXPENSES, &stats);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(
            &env,
            "Expense Created with ID: {}. Amount per person: {}",
            count,
            amount_per_person
        );

        count
    }

    // Function 2: Record payment for an expense
    pub fn pay_share(env: Env, payer: Address, expense_id: u64) -> bool {
        // Require authentication
        payer.require_auth();

        // Get expense
        let expense = Self::get_expense(env.clone(), expense_id);

        // Check if expense exists
        if expense.expense_id == 0 {
            log!(&env, "Expense not found");
            panic!("Expense not found!");
        }

        // Check if expense is already settled
        if expense.is_settled {
            log!(&env, "Expense is already settled");
            panic!("Already settled!");
        }

        // Check if member has already paid
        let payment_key = PaymentRecord::Payment(expense_id, payer.clone());
        if env.storage().instance().has(&payment_key) {
            log!(&env, "You have already paid for this expense");
            panic!("Already paid!");
        }

        // Record payment
        env.storage().instance().set(&payment_key, &true);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(
            &env,
            "Payment recorded for Expense ID: {} by member",
            expense_id
        );

        true
    }

    // Function 3: Settle/close an expense (only creator can settle)
    pub fn settle_expense(env: Env, settler: Address, expense_id: u64) {
        // Require authentication
        settler.require_auth();

        // Get expense
        let mut expense = Self::get_expense(env.clone(), expense_id);

        // Check if expense exists
        if expense.expense_id == 0 {
            log!(&env, "Expense not found");
            panic!("Expense not found!");
        }

        // Check if caller is the person who paid
        if expense.paid_by != settler {
            log!(&env, "Only the payer can settle this expense");
            panic!("Unauthorized!");
        }

        // Check if already settled
        if expense.is_settled {
            log!(&env, "Expense is already settled");
            panic!("Already settled!");
        }

        // Mark expense as settled
        expense.is_settled = true;

        // Update statistics
        let mut stats = Self::get_expense_stats(env.clone());
        stats.active_expenses -= 1;
        stats.settled_expenses += 1;

        // Store updated data
        env.storage()
            .instance()
            .set(&ExpenseBook::Expense(expense_id), &expense);
        env.storage().instance().set(&ALL_EXPENSES, &stats);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Expense ID: {} has been settled", expense_id);
    }

    // Function 4: Get expense details
    pub fn get_expense(env: Env, expense_id: u64) -> Expense {
        let key = ExpenseBook::Expense(expense_id);

        env.storage().instance().get(&key).unwrap_or(Expense {
            expense_id: 0,
            title: String::from_str(&env, "Not_Found"),
            total_amount: 0,
            paid_by: Address::from_string(&String::from_str(
                &env,
                "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            )),
            created_at: 0,
            num_members: 0,
            amount_per_person: 0,
            is_settled: false,
        })
    }

    // Function 5: Get expense statistics
    pub fn get_expense_stats(env: Env) -> ExpenseStats {
        env.storage()
            .instance()
            .get(&ALL_EXPENSES)
            .unwrap_or(ExpenseStats {
                total_expenses: 0,
                total_amount_split: 0,
                active_expenses: 0,
                settled_expenses: 0,
            })
    }

    // Function 6: Check if a member has paid their share
    pub fn has_paid(env: Env, expense_id: u64, member: Address) -> bool {
        let payment_key = PaymentRecord::Payment(expense_id, member);
        env.storage().instance().has(&payment_key)
    }
}
