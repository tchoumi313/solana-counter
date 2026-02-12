pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}


use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
};

use crate::instructions::CounterInstructions;

pub mod instructions;

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct CounterAccount {
    pub counter: u32,
}

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instructions_data: &[u8],
) -> ProgramResult {
    msg!("Counter program entry point");

    let instruction: CounterInstructions = CounterInstructions::unpack(instructions_data)?;

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    let mut counter_account = CounterAccount::try_from_slice(&account.data.borrow())?;

    match instruction {
        CounterInstructions::Increment(args) => {
            counter_account.counter += args.value;
        }
        CounterInstructions::Decrement(args) => {
            counter_account.counter = counter_account.counter.saturating_sub(args.value);
        }
        CounterInstructions::Reset => {
            counter_account.counter = 0;
        }
        CounterInstructions::Update(args) => {
            counter_account.counter = args.value;
        }
    }

    counter_account.serialize(&mut &mut account.data.borrow_mut()[..])?;
    Ok(())
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::instructions::UpdateArgs;

    #[test]
    fn test_increment_with_value() {
        let mut counter = CounterAccount { counter: 5 };
        let args = UpdateArgs { value: 3 };
        let instruction = CounterInstructions::Increment(args);
        
        // Simulate increment
        match instruction {
            CounterInstructions::Increment(args) => {
                counter.counter += args.value;
            }
            _ => {}
        }
        
        assert_eq!(counter.counter, 8);
    }
    
    #[test]
    fn test_decrement_with_value() {
        let mut counter = CounterAccount { counter: 5 };
        let args = UpdateArgs { value: 3 };
        
        counter.counter = counter.counter.saturating_sub(args.value);
        assert_eq!(counter.counter, 2);
    }
    
    #[test]
    fn test_decrement_underflow() {
        let mut counter = CounterAccount { counter: 2 };
        let args = UpdateArgs { value: 5 };
        
        counter.counter = counter.counter.saturating_sub(args.value);
        assert_eq!(counter.counter, 0);
    }
}