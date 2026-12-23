//! Outils de calcul exploratoires. Ils ne constituent pas un protocole DLC.

/// Paiement de A pour un prix entier, en unités choisies par l'utilisateur.
/// Les montants sont en satoshis. La division entière s'arrondit vers zéro.
pub fn capped_forward(
    collateral: u64,
    base: u64,
    slope_num: i64,
    slope_den: u64,
    price: i64,
    strike: i64,
) -> Result<(u64, u64), &'static str> {
    if slope_den == 0 {
        return Err("dénominateur nul");
    }
    if base > collateral {
        return Err("paiement initial supérieur au collatéral");
    }
    let delta = i128::from(price) - i128::from(strike);
    let adjustment = i128::from(slope_num)
        .checked_mul(delta)
        .ok_or("dépassement du calcul")?
        / i128::from(slope_den);
    let raw = i128::from(base)
        .checked_add(adjustment)
        .ok_or("dépassement du calcul")?;
    let a = raw.clamp(0, i128::from(collateral)) as u64;
    Ok((a, collateral - a))
}

/// Intervalles inclusifs consécutifs de même paiement, obtenus par énumération.
#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
    pub a: u64,
    pub b: u64,
}

pub fn enumerate_intervals(
    min: i64,
    max: i64,
    collateral: u64,
    base: u64,
    slope_num: i64,
    slope_den: u64,
    strike: i64,
) -> Result<Vec<Interval>, &'static str> {
    if min > max {
        return Err("bornes inversées");
    }
    if i128::from(max) - i128::from(min) + 1 > 1_000_000 {
        return Err("étendue supérieure à un million d'issues");
    }
    let mut result: Vec<Interval> = Vec::new();
    for price in min..=max {
        let (a, b) = capped_forward(collateral, base, slope_num, slope_den, price, strike)?;
        match result.last_mut() {
            Some(last) if last.a == a && last.b == b => last.end = price,
            _ => result.push(Interval {
                start: price,
                end: price,
                a,
                b,
            }),
        }
    }
    Ok(result)
}
