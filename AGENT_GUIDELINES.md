This file provides guidance to the Code agent when working with code in this repository.

## Project Overview

This is a Python scaffold project for BeyondCoding using `uv` for dependency management.

## Dependencies & Package Management

- **Package Manager**: `uv` (Python package manager)
- **Python Version**: 3.13+
- **Install dependencies**: `uv sync`
- **Install with dev dependencies**: `uv sync --extra dev --extra test`

## Common Commands

### Running the Application
```bash
uv run python main.py
```

### Testing
```bash
# Run all tests
uv run pytest

# Run a specific test file
uv run pytest tests/test_hello.py

# Run a specific test function
uv run pytest tests/test_hello.py::test_get_hello_message
```

### Code Quality

**Formatting:**
```bash
# Format code
uv run ruff format

# Check formatting without modifying
uv run ruff format --check
```

**Linting:**
```bash
# Lint code
uv run ruff check
```

## CI/CD Pipeline

The project uses GitLab CI with three jobs:
1. **test**: Runs pytest with Python 3.11
2. **format-check**: Verifies code formatting with ruff
3. **lint**: Runs ruff linting checks

All CI jobs install dependencies using `uv sync --extra dev --extra test`.

## Code Architecture

- **Entry Point**: `main.py` - Simple entry point that calls `python_scaffold.hello.get_hello_message()`
- **Package**: `python_scaffold/` - Main package directory containing application code
- **Tests**: `tests/` - Test directory using pytest

This is a minimal scaffold intended to be replaced with actual application code. The example `get_hello_message()` function in `python_scaffold/hello.py:1` should be removed when building real functionality.

## Ruff Configuration

- **Line length**: 88 characters
- **Quote style**: Double quotes
- **Lint rules**: E (pycodestyle errors), F (pyflakes), W (pycodestyle warnings), I (isort)

## Guidelines

- The repository is hosted on GitLab. A `.gitlab-ci.yml` file should be present
  and updated when necessary.
- Always run the `uv run ruff format` command before committing.
- Update the `.env.example` file when new required environment variables are added.
- Replace `python_scaffold` with a proper project name once a user starts updating
  the scaffold.

