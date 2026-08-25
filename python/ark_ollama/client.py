"""Client implementation for ARK Ollama Engine."""

import json
import time
from typing import AsyncIterator, Dict, Iterator, List, Optional
import httpx

from .types import GenerateChunk, GenerateOptions, ModelInfo


class ArkClient:
    """Synchronous Client for ARK Ollama Server."""

    def __init__(self, base_url: str = "http://127.0.0.1:11500", timeout: float = 300.0):
        self.base_url = base_url.rstrip("/")
        self.client = httpx.Client(base_url=self.base_url, timeout=timeout)

    def list_models(self) -> List[ModelInfo]:
        """List all models registered in the ARK runtime."""
        resp = self.client.get("/api/tags")
        resp.raise_for_status()
        data = resp.json().get("models", [])
        return [
            ModelInfo(
                name=m.get("name", ""),
                id=m.get("digest", m.get("id", "")),
                size_mb=m.get("size", 0) // (1024 * 1024),
                modified=m.get("modified_at", "unknown"),
            )
            for m in data
        ]

    def generate(
        self,
        model: str,
        prompt: str,
        system: Optional[str] = None,
        options: Optional[GenerateOptions] = None,
    ) -> str:
        """Run blocking generation and return complete text."""
        chunks = list(self.generate_stream(model=model, prompt=prompt, system=system, options=options))
        return "".join(c.response for c in chunks)

    def generate_stream(
        self,
        model: str,
        prompt: str,
        system: Optional[str] = None,
        options: Optional[GenerateOptions] = None,
    ) -> Iterator[GenerateChunk]:
        """Stream generated tokens in real time with telemetry."""
        payload: Dict[str, Any] = {
            "model": model,
            "prompt": prompt,
            "stream": True,
        }
        if system:
            payload["system"] = system
        if options:
            payload["options"] = options.model_dump(exclude_none=True)

        with self.client.stream("POST", "/api/generate", json=payload) as resp:
            resp.raise_for_status()
            for line in resp.iter_lines():
                line = line.strip()
                if not line:
                    continue
                try:
                    data = json.loads(line)
                    yield GenerateChunk(
                        model=data.get("model", model),
                        created_at=data.get("created_at", ""),
                        response=data.get("response", ""),
                        done=data.get("done", False),
                        done_reason=data.get("done_reason"),
                        total_duration_ns=data.get("total_duration"),
                        eval_count=data.get("eval_count"),
                        eval_duration_ns=data.get("eval_duration"),
                    )
                except json.JSONDecodeError:
                    continue


class AsyncArkClient:
    """Asynchronous Client for ARK Ollama Server."""

    def __init__(self, base_url: str = "http://127.0.0.1:11500", timeout: float = 300.0):
        self.base_url = base_url.rstrip("/")
        self.client = httpx.AsyncClient(base_url=self.base_url, timeout=timeout)

    async def list_models(self) -> List[ModelInfo]:
        resp = await self.client.get("/api/tags")
        resp.raise_for_status()
        data = resp.json().get("models", [])
        return [
            ModelInfo(
                name=m.get("name", ""),
                id=m.get("digest", m.get("id", "")),
                size_mb=m.get("size", 0) // (1024 * 1024),
                modified=m.get("modified_at", "unknown"),
            )
            for m in data
        ]

    async def generate(
        self,
        model: str,
        prompt: str,
        system: Optional[str] = None,
        options: Optional[GenerateOptions] = None,
    ) -> str:
        text = []
        async for chunk in self.generate_stream(model, prompt, system, options):
            text.append(chunk.response)
        return "".join(text)

    async def generate_stream(
        self,
        model: str,
        prompt: str,
        system: Optional[str] = None,
        options: Optional[GenerateOptions] = None,
    ) -> AsyncIterator[GenerateChunk]:
        payload = {
            "model": model,
            "prompt": prompt,
            "stream": True,
        }
        if system:
            payload["system"] = system
        if options:
            payload["options"] = options.model_dump(exclude_none=True)

        async with self.client.stream("POST", "/api/generate", json=payload) as resp:
            resp.raise_for_status()
            async for line in resp.aiter_lines():
                line = line.strip()
                if not line:
                    continue
                try:
                    data = json.loads(line)
                    yield GenerateChunk(
                        model=data.get("model", model),
                        created_at=data.get("created_at", ""),
                        response=data.get("response", ""),
                        done=data.get("done", False),
                        done_reason=data.get("done_reason"),
                        total_duration_ns=data.get("total_duration"),
                        eval_count=data.get("eval_count"),
                        eval_duration_ns=data.get("eval_duration"),
                    )
                except json.JSONDecodeError:
                    continue

    async def close(self):
        await self.client.aclose()
