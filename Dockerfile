FROM python:3.14-slim
COPY --from=ghcr.io/astral-sh/uv:0.13.12 /uv /bin/uv

WORKDIR /app
COPY pyproject.toml uv.lock ./
RUN uv sync --locked --no-dev --compile-bytecode --no-cache

COPY LICENSE ./
COPY config ./config
COPY minos ./minos
ENV PATH="/app/.venv/bin:$PATH" PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
USER nobody
EXPOSE 8080
CMD ["uvicorn", "minos.app:app", "--host", "0.0.0.0", "--port", "8080", "--no-access-log"]
