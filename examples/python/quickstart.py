#!/usr/bin/env python3
"""Quickstart example using ARK Ollama Python SDK."""

import sys
from ark_ollama import ArkClient, GenerateOptions

def main():
    client = ArkClient(base_url="http://127.0.0.1:11500")
    
    print("=== Registered Models in ARK Engine ===")
    for model in client.list_models():
        print(f"  • {model.name:<35} ({model.size_mb} MB)")
    print()

    target_model = "arkcompact-qwen-gold"
    prompt = "Write a fast parallel QuickSort in Rust using Rayon."

    print(f"=== Streaming Generation from [{target_model}] ===")
    opts = GenerateOptions(temperature=0.6, num_ctx=16384)
    
    for chunk in client.generate_stream(model=target_model, prompt=prompt, options=opts):
        print(chunk.response, end="", flush=True)
        if chunk.done:
            print(f"\n\n[Done | Speed: {chunk.tokens_per_second:.1f} tok/s | Latency: {chunk.latency_seconds:.2f}s]")

if __name__ == "__main__":
    main()
