use super::*;

#[test]
fn retries_back_off_and_then_stay_hourly() {
    let secs: Vec<u64> = (1..8).map(|n| retry_delay(n).as_secs()).collect();
    assert_eq!(secs, [15, 60, 300, 900, 3600, 3600, 3600]);
}
