"""Data structures for ARK Ollama SDK."""

from typing import Any, Dict, List, Optional
from pydantic import BaseModel, Field


class GenerateOptions(BaseModel):
    temperature: Optional[float] = 0.6
    top_p: Optional[float] = 0.95
    top_k: Optional[int] = 40
    num_ctx: Optional[int] = 32768
    num_thread: Optional[int] = None
    speculative_draft_model: Optional[str] = None
    enable_htcv4: bool = True


class GenerateChunk(BaseModel):
    model: str
    created_at: str
    response: str
    done: bool = False
    done_reason: Optional[str] = None
    total_duration_ns: Optional[int] = None
    eval_count: Optional[int] = None
    eval_duration_ns: Optional[int] = None

    @property
    def tokens_per_second(self) -> Optional[f32]:
        if self.eval_count and self.eval_duration_ns and self.eval_duration_ns > 0:
            return (self.eval_count / self.eval_duration_ns) * 1e9
        return None

    @property
    def latency_seconds(self) -> Optional[float]:
        if self.total_duration_ns:
            return self.total_duration_ns / 1e9
        return None


class ModelInfo(BaseModel):
    name: str
    id: str
    size_mb: int
    modified: str
