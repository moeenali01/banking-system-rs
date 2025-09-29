use std::io::{self, Write};

#[derive(Debug)]
struct Account {
    account_number: u32,
    name: String,
    balance: f64,
}

fn main(){
    let mut accounts: Vec<Account> = Vec::new();
    loop {
        println!("Select an option:");
        println!("1. Create an account");
        println!("2. Deposit");
        println!("3. Withdraw");
        println!("4. Display balance");
        println!("5. Fetch account number");
        println!("6. Exit");
        let choice = input("Enter your choice: ");
        match choice.trim() {
            "1" => create_account(&mut accounts),
            "2" => deposit(&mut accounts),
            "3" => withdraw(&mut accounts),
            "4" => display_balance(&mut accounts),
            "5" => { 
                let _account_num = fetch_account_number(&accounts);  // Remove mut
            },
            "6" => break,
            _ => println!("Invalid choice. Please try again."),
        }
    }

}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()
}

fn create_account(accounts: &mut Vec<Account>) {
    let name = input("Enter account holder name: ");
    let initial_balance = input("Enter initial balance: ");
    let account_number = accounts.len() as u32 + 1;

    let account = Account {
        account_number: account_number,
        name,
        balance: initial_balance.parse().unwrap_or(0.0),
    };
    accounts.push(account);
    println!("Account created successfully!");
}

fn deposit(accounts: &mut Vec<Account>) {
    let account_number = input("Enter account number: ");
    let amount = input("Enter deposit amount: ");

    if let (Ok(account_number), Ok(amount)) = (account_number.parse::<u32>(), amount.parse::<f64>()) {
        if let Some(account) = accounts.iter_mut().find(|a| a.account_number == account_number) {
            account.balance += amount;
            println!("Deposit successful!");
        } else {
            println!("Account not found.");
        }
    } else {
        println!("Invalid input.");
    }
}

fn withdraw(accounts: &mut Vec<Account>) {
    let account_number = input("Enter account number: ");
    let amount = input("Enter withdrawal amount: ");

    if let (Ok(account_number), Ok(amount)) = (account_number.parse::<u32>(), amount.parse::<f64>()) {
        if let Some(account) = accounts.iter_mut().find(|a| a.account_number == account_number) {
            if account.balance >= amount {
                account.balance -= amount;
                println!("Withdrawal successful!");
            } else {
                println!("Insufficient funds.");
            }
        } else {
            println!("Account not found.");
        }
    } else {
        println!("Invalid input.");
    }
}

fn display_balance(accounts: &mut Vec<Account>) {
    let account_number = input("Enter account number: ");

    if let Ok(account_number) = account_number.parse::<u32>() {
        if let Some(account) = accounts.iter().find(|a| a.account_number == account_number) {
            println!("Account balance: {}", account.balance);
        } else {
            println!("Account not found.");
        }
    } else {
        println!("Invalid input.");
    }
}

fn fetch_account_number(accounts:&Vec<Account>)->u32{
    let account_name=input("Enter account name: ");
    if let Some(account)=accounts.iter().find(|a|a.name==account_name){
        println!("Account number: {}",account.account_number);
        account.account_number
    } else{
        println!("Account not found.");
        0
    }     
}