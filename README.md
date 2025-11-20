# Dompet CLI

Dompet is a Malaysian personal finance agent that runs locally. It focuses on giving actionable guidance, quick calculations, and routing your questions to a local LLM (such as Ollama) with the system prompt:

> you are dompet, a malaysian finance advisor

Bank statements (PDF or CSV) can be stored anywhere in your repo; point Dompet to them via configuration overrides when needed.

### Data handling and memory

Dompet does not automatically ingest or memorize any numbers from your statements. The `statement_dir` configuration is only passed to the model as context; it is not parsed or persisted by the CLI. If you want Dompet to remember a base salary or other figures, you will need to provide them in each command (for now) or extend the finance tooling to read and summarize your files.

## Quickstart

Install the CLI globally:

```shell
npm install -g dompet
```

Then run:

```shell
dompet tools
```

The tools view shows available calculators and confirms your configuration. Use `-c key=value` overrides to adjust defaults (for example, `-c statement_dir="./statements"`).

### Core commands

- `dompet advice "How should I allocate my bonus?"` – forwards your query to the configured local model for reasoning with the Dompet system prompt.
- `dompet calculate epf --income 6500 --voluntary 200` – estimates monthly EPF contributions including optional voluntary top-ups.
- `dompet calculate loan --amount 450000 --rate 3.9 --years 30` – previews an amortized repayment schedule.
- `dompet calculate investment --principal 10000 --monthly 500 --rate 5 --years 10` – projects long-term savings with compounding.
- `dompet calculate tax --income 90000 --deductions 12000` – provides a rough Malaysian tax estimate with relief reminders.

All commands accept `--model <name>` on `advice` to pick a specific local LLM. By default, Dompet targets `ollama:llama3` and gracefully degrades with a textual hint if the model is unavailable.

### Finance tooling placeholders

Dompet ships with stubs for richer integrations:

- **EPF calculator** – break down employee/employer shares and voluntary contributions.
- **Investment/loan calculator** – compare interest scenarios and amortization.
- **Tax estimator and rebates** – surface chargeable income, reliefs, and rebate reminders.

These placeholders are ready to be wired to more advanced datasets or APIs without changing the CLI surface.

### Completions

Generate shell completions with:

```shell
dompet completion --shell bash > /usr/local/share/bash-completion/completions/dompet
```

Adjust the output path per your shell.
