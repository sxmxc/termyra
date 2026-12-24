"""Validate project agent definitions without launching a Codex session."""
from pathlib import Path
import tomllib

for path in Path(".codex/agents").glob("*.toml"):
    try:
        agent = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise ValueError(f"{path}: {error}") from error
    if agent.get("name") != path.stem.replace("-", "_"):
        raise ValueError(f"{path}: agent name must match its filename")
    for field in ("description", "developer_instructions"):
        if not isinstance(agent.get(field), str) or not agent[field].strip():
            raise ValueError(f"{path}: expected nonempty {field}")
