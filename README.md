# ⚡ ARK Ollama SDK & CLI
**Official High-Performance Client Library for the Sovereign ARK AI Inference Runtime**

[![CI](https://github.com/arkheioncorp/ark-ollama-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/arkheioncorp/ark-ollama-sdk/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Python Version](https://img.shields.io/badge/python-3.9%2B-blue)](https://pypi.org/project/ark-ollama/)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://crates.io/crates/ark-sdk)

ARK Ollama is a high-throughput, sovereign LLM runtime engineered in Rust. It pairs non-Euclidean **Poincaré Hyperbolic Quantization** with **HTCV4 (15x Holographic KV-Cache Compression)** and **Speculative Draft Acceleration** to execute frontier 32B+ models at 60+ tok/s on local consumer and workstation hardware.

This repository contains the **official multi-language Client SDKs (Python & Rust)** and the standalone **`ark` CLI binary**.

---

## 🚀 Quickstart

### 🐍 Python SDK

```bash
pip install ark-ollama
```

```python
from ark_ollama import ArkClient, GenerateOptions

client = ArkClient(base_url="http://127.0.0.1:11500")

# Stream tokens with real-time telemetry
for chunk in client.generate_stream(
    model="qwen2.5-coder-32b-arkcompact-gold",
    prompt="Write a lock-free SPMC Ring Buffer in Rust with AtomicUsize.",
    options=GenerateOptions(temperature=0.6, num_ctx=32768)
):
    print(chunk.response, end="", flush=True)
    if chunk.done:
        print(f"\n[Speed: {chunk.tokens_per_second:.1f} tok/s | TTFT: {chunk.latency_seconds:.2f}s]")
```

---

### 🦀 Rust SDK & CLI

#### 1. CLI Usage

Install the `ark` CLI tool:
```bash
cargo install --path rust/
```

```bash
# List local registered models
ark list

# Stream generation from a frontier coder model
ark run qwen2.5-coder-32b-arkcompact-gold "Implement Raft consensus election in Rust."

# Benchmark throughput and TTFT
ark bench --model qwen2.5-coder-32b-arkcompact-gold
```

#### 2. Rust Library Usage

```toml
[dependencies]
ark-sdk = "0.1.0"
tokio = { version = "1", features = ["full"] }
```

```rust
use ark_sdk::{ArkClient, GenerateRequest};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = ArkClient::new("http://127.0.0.1:11500");

    let req = GenerateRequest {
        model: "qwen2.5-coder-32b-arkcompact-gold".into(),
        prompt: "Explain AdS/CFT holographic entropy.".into(),
        system: None,
        stream: true,
        options: None,
    };

    client.generate_stream(req, |chunk| {
        print!("{}", chunk.response);
        io::stdout().flush().unwrap();
        true
    }).await?;

    Ok(())
}
```

---

## 🏛️ Supported Models

Compressed model weights are available on Hugging Face:
- [`arkheioncorp/qwen2.5-coder-32b-arkcompact-gold`]([https://huggingface.co/arkheioncorp/qwen2.5-coder-32b-arkcompact-gold](https://huggingface.co/Ooriginador/qwen2.5-coder-32b-arkcompact-gold)) (32.76B parameters / 17.90 GB — 92.7% HumanEval)
- [`arkheioncorp/qwen2.5-3b-arkcompact-gold`](https://huggingface.co/arkheioncorp/qwen2.5-3b-arkcompact-gold) (3.09B parameters / 1.77 GB — Fast Speculative Draft)

---

## 🛡️ Architecture & Security

* **100% On-Premises**: Zero network egress; all tensors are processed locally via direct DMA / ROCm / Vulkan / CPU SIMD.
* **Lock-Free Concurrency**: SPMC Ring Buffer transfers tokens at 230M tokens/s with zero heap allocation per token.
* **Holographic Memory**: HTCV4 compresses long KV-caches by 15.06x, enabling 128k context windows without out-of-memory crashes.

---

## 📄 License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
