//! Single-op timings for leanXMSS and leanSPHINCS (no aggregation).
//!
//! ```text
//! cargo run -p single_bench --release
//! ```

use std::time::Instant;

fn mean_ns(samples: &[u128]) -> f64 {
    samples.iter().sum::<u128>() as f64 / samples.len() as f64
}

fn main() {
    let message = [0x42u8; 32];
    let iters = std::env::var("BENCH_ITERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(50usize);
    let warmup = iters.max(5) / 5;

    // leanXMSS: pruned key over a small leaf range (full key_gen hashes 2^32 leaves).
    let seed = [0x01u8; 32];
    let t0 = Instant::now();
    let xmss_sk = lean_xmss::LeanXmssExpandedSecretKey::pruned(&seed, 0..=1023)
        .expect("pruned key");
    let xmss_keygen_ms = t0.elapsed().as_secs_f64() * 1e3;
    let xmss_pk = xmss_sk.public_key();

    for i in 0..warmup {
        let _ = lean_xmss::sign(&xmss_sk, &message, i as u32);
    }
    let mut xmss_sign_ns = Vec::with_capacity(iters);
    let mut sig = lean_xmss::sign(&xmss_sk, &message, 0);
    for i in 0..iters {
        let leaf = (i as u32) % 1024;
        let t = Instant::now();
        sig = lean_xmss::sign(&xmss_sk, &message, leaf);
        xmss_sign_ns.push(t.elapsed().as_nanos());
    }
    assert!(lean_xmss::verify(&xmss_pk, &message, &sig));

    let mut xmss_verify_ns = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        assert!(lean_xmss::verify(&xmss_pk, &message, &sig));
        xmss_verify_ns.push(t.elapsed().as_nanos());
    }

    // leanSPHINCS: stateless; key_gen builds the top tree once.
    let sphincs_seed = [0x02u8; 32];
    let t0 = Instant::now();
    let sphincs_pk = lean_sphincs::key_gen(&sphincs_seed);
    let sphincs_keygen_ms = t0.elapsed().as_secs_f64() * 1e3;

    for _ in 0..warmup {
        let _ = lean_sphincs::sign(&sphincs_seed, &message);
    }
    let mut sphincs_sign_ns = Vec::with_capacity(iters);
    let mut sphincs_sig = lean_sphincs::sign(&sphincs_seed, &message);
    for _ in 0..iters {
        let t = Instant::now();
        sphincs_sig = lean_sphincs::sign(&sphincs_seed, &message);
        sphincs_sign_ns.push(t.elapsed().as_nanos());
    }
    assert!(lean_sphincs::verify(&sphincs_pk, &message, &sphincs_sig));

    let mut sphincs_verify_ns = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        assert!(lean_sphincs::verify(&sphincs_pk, &message, &sphincs_sig));
        sphincs_verify_ns.push(t.elapsed().as_nanos());
    }

    println!("pqsignature single-op bench (iters={iters})");
    println!();
    println!("leanXMSS (pruned leaves 0..=1023)");
    println!("  keygen (pruned) : {xmss_keygen_ms:.3} ms");
    println!("  sign            : {:.3} µs  ({:.1}/s)", mean_ns(&xmss_sign_ns) / 1e3, 1e9 / mean_ns(&xmss_sign_ns));
    println!("  verify          : {:.3} µs  ({:.1}/s)", mean_ns(&xmss_verify_ns) / 1e3, 1e9 / mean_ns(&xmss_verify_ns));
    println!("  sig size        : {} bytes", lean_xmss::SIG_SIZE);
    println!();
    println!("leanSPHINCS");
    println!("  keygen          : {sphincs_keygen_ms:.3} ms");
    println!("  sign            : {:.3} µs  ({:.1}/s)", mean_ns(&sphincs_sign_ns) / 1e3, 1e9 / mean_ns(&sphincs_sign_ns));
    println!("  verify          : {:.3} µs  ({:.1}/s)", mean_ns(&sphincs_verify_ns) / 1e3, 1e9 / mean_ns(&sphincs_verify_ns));
    println!("  sig size        : {} bytes", lean_sphincs::SIG_SIZE);
}
