use fraud_stream_engine::{decision, risk_score, AccountProfile, Transaction};

fn main() {
    let tx = Transaction {
        account_id: "acct-11".to_string(),
        amount: 220.0,
        country: "US".to_string(),
        hour: 14,
    };
    let profile = AccountProfile {
        home_country: "US".to_string(),
        avg_amount: 80.0,
        tx_last_hour: 3,
    };
    let score = risk_score(&tx, &profile);
    println!("score={score}, decision={}", decision(score));
}
