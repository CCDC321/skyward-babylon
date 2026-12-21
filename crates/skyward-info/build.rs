use std::time::{SystemTime, UNIX_EPOCH};

/// Build stamp in China Standard Time, `YYYYMMDDHHMM`.
fn now_cst() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after epoch").as_secs() as i64 + 8 * 3600;
    let days = secs.div_euclid(86_400);
    let day = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let (hh, mm) = (day / 3600, (day % 3600) / 60);
    format!("{y:04}{m:02}{d:02}{hh:02}{mm:02}")
}

fn main() {
    println!("cargo:rerun-if-env-changed=SKYWARD_BUILD_STAMP");
    let stamp = std::env::var("SKYWARD_BUILD_STAMP").unwrap_or_else(|_| now_cst());
    assert!(
        stamp.len() == 12 && stamp.bytes().all(|b| b.is_ascii_digit()),
        "SKYWARD_BUILD_STAMP must be 12 digits (YYYYMMDDHHMM), got {stamp:?}"
    );
    println!("cargo:rustc-env=SKYWARD_BUILD_STAMP={stamp}");
}