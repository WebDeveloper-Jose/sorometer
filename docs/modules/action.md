# Module: action

Label: `module:action`

The GitHub Action in `action.yml`: a composite action that builds sorometer from its own checkout with `cargo install --path`, runs `sorometer run` with the given inputs, writes the JSON report and appends the Markdown report to the job summary.

| Path | What it holds |
|---|---|
| `action.yml` | Inputs, outputs and steps |
| `.github/workflows/ci.yml` (`examples` job) | Runs the action on the example contracts on every pull request |

## Rules

- Inputs reach the shell through `env:`, never by interpolating `${{ }}` into scripts.
- A missing baseline file is skipped, so the first run on a new branch still works.

## Outputs

| Output | Value |
|---|---|
| `report` | Path of the JSON report |
| `failed` | `true` when a check failed or the run could not complete, otherwise `false` |
| `findings` | Number of findings, failures and warnings together |

The outputs are set before the step fails, so a later step can read them with `if: always()`:

```yaml
- id: sorometer
  uses: sorocon-labs/sorometer@main
- if: always() && steps.sorometer.outputs.failed == 'true'
  run: echo "sorometer found ${{ steps.sorometer.outputs.findings }} problem(s)"
```

## Monorepos

When the contracts live in a subdirectory, set `working-directory`. `config`, `baseline`, `budget` and `output` are then relative to it, and so is the `report` output:

```yaml
- uses: sorocon-labs/sorometer@main
  with:
    working-directory: contracts
    config: sorometer.toml          # contracts/sorometer.toml
    budget: budget.toml             # contracts/budget.toml
```
