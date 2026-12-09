# pqsignature

长期维护的抗量子签名算法仓库，当前包含从 [leanEthereum/leanVM](https://github.com/leanEthereum/leanVM)（`bindings-v0.21.0`）抽出的：

- **leanXMSS**（`crates/lean_xmss`）
- **leanSPHINCS**（`crates/lean_sphincs`）
- 共享哈希 **keccak256**（`crates/keccak256`）

本仓库**不包含** STARK 聚合 / leanVM prover。只关心单次 keygen / sign / verify。

上游协议文档：

- [leanXMSS.pdf](https://github.com/leanEthereum/leanVM/releases/download/doc-latest/leanXMSS.pdf)
- [leanSPHINCS.pdf](https://github.com/leanEthereum/leanVM/releases/download/doc-latest/leanSPHINCS.pdf)

许可与上游一致：MIT OR Apache-2.0。

## Toolchain

需要较新的 Rust（仓库钉住 `1.100.1`，见 `rust-toolchain.toml`）。`keccak256` 使用了 `cfg_select` 等较新语言项。

```bash
rustup show   # 进入目录后应自动选用 1.100.1
cargo test --release -p lean_xmss -p lean_sphincs -p keccak256
```

## Single-op bench

```bash
cargo run -p single_bench --release
# optional: BENCH_ITERS=100 cargo run -p single_bench --release
```

说明：

- leanXMSS 全树 `key_gen` 会哈希 \(2^{32}\) 叶子，极慢；bench 使用 `pruned(0..=1023)`。
- leanSPHINCS 无状态；单密钥最多签约 \(2^{30}\) 条消息。

## Crates

| Crate | 作用 |
| --- | --- |
| `keccak256` | Ethereum Keccak-256 |
| `lean_xmss` | leanXMSS |
| `lean_sphincs` | leanSPHINCS |
| `single_bench` | 单次性能计时 |

## Upstream

代码来自 leanVM；本仓库为 PLabs 长期维护的签名算法子集，可独立演进（API、参数、测试与文档）。
