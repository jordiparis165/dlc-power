use dlc_power::{capped_forward, enumerate_intervals};

#[test]
fn negative_prices_and_clipping() {
    assert_eq!(capped_forward(100, 50, 10, 1, -10, 0), Ok((0, 100)));
    assert_eq!(capped_forward(100, 50, 10, 1, 0, 0), Ok((50, 50)));
    assert_eq!(capped_forward(100, 50, 10, 1, 10, 0), Ok((100, 0)));
}
#[test]
fn reject_invalid_inputs_and_overflow() {
    assert!(capped_forward(100, 101, 1, 1, 0, 0).is_err());
    assert!(capped_forward(100, 50, 1, 0, 0, 0).is_err());
    assert!(enumerate_intervals(2, 1, 100, 50, 1, 1, 0).is_err());
    assert!(enumerate_intervals(0, 1_000_000, 100, 50, 1, 1, 0).is_err());
    assert_eq!(
        capped_forward(u64::MAX, 0, i64::MIN, 1, i64::MIN, i64::MAX),
        Ok((u64::MAX, 0))
    );
}
#[test]
fn intervals_partition_domain_and_preserve_payout() {
    for slope in -5..=5 {
        for denominator in 1..=5 {
            let rows = enumerate_intervals(-30, 30, 100, 50, slope, denominator, 2).unwrap();
            assert_eq!(rows.first().unwrap().start, -30);
            assert_eq!(rows.last().unwrap().end, 30);
            for pair in rows.windows(2) {
                assert_eq!(pair[0].end + 1, pair[1].start);
                assert_ne!(pair[0].a, pair[1].a);
            }
            for row in rows {
                for p in row.start..=row.end {
                    let (a, b) = capped_forward(100, 50, slope, denominator, p, 2).unwrap();
                    assert_eq!((a, b), (row.a, row.b));
                    assert_eq!(a + b, 100);
                }
            }
        }
    }
}
