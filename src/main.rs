use dlc_power::enumerate_intervals;
use std::{env, process};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 8 || args[0] != "explore" {
        return Err("Usage : dlc-power explore MIN MAX COLLATERAL BASE PENTE_NUM PENTE_DEN STRIKE\nPrix entiers en unités identiques ; montants en satoshis.".into());
    }
    let parse_i = |i: usize| {
        args[i]
            .parse::<i64>()
            .map_err(|_| format!("entier invalide : {}", args[i]))
    };
    let parse_u = |i: usize| {
        args[i]
            .parse::<u64>()
            .map_err(|_| format!("entier positif invalide : {}", args[i]))
    };
    let intervals = enumerate_intervals(
        parse_i(1)?,
        parse_i(2)?,
        parse_u(3)?,
        parse_u(4)?,
        parse_i(5)?,
        parse_u(6)?,
        parse_i(7)?,
    )
    .map_err(str::to_owned)?;
    println!("min,max,paiement_a_sat,paiement_b_sat");
    for i in &intervals {
        println!("{},{},{},{}", i.start, i.end, i.a, i.b);
    }
    eprintln!(
        "{} intervalles de paiement ; ce nombre ne représente pas nécessairement le nombre de CET.",
        intervals.len()
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(2);
    }
}
