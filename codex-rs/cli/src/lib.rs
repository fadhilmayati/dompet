use codex_common::CliConfigOverrides;
use serde::{Deserialize, Serialize};
use toml::Value;

pub const SYSTEM_PROMPT: &str = "you are dompet, a malaysian finance advisor";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DompetConfig {
    pub system_prompt: String,
    pub model: String,
    pub statement_dir: String,
}

impl Default for DompetConfig {
    fn default() -> Self {
        Self {
            system_prompt: SYSTEM_PROMPT.to_string(),
            model: "ollama:llama3".to_string(),
            statement_dir: "~/.dompet/statements".to_string(),
        }
    }
}

pub fn load_config(overrides: &CliConfigOverrides) -> anyhow::Result<DompetConfig> {
    let raw = toml::to_string(&DompetConfig::default())?;
    let mut value: Value = raw.parse()?;
    overrides
        .apply_on_value(&mut value)
        .map_err(anyhow::Error::msg)?;
    let parsed: DompetConfig = value.try_into()?;
    Ok(parsed)
}

#[derive(Debug, Clone)]
pub struct FinanceToolingOverview {
    pub epf_calculator: String,
    pub investment_and_loan: String,
    pub tax_estimator: String,
}

pub fn finance_tools_overview() -> FinanceToolingOverview {
    FinanceToolingOverview {
        epf_calculator:
            "Compute employer/employee EPF splits and voluntary top-ups for Malaysian contributors.".to_string(),
        investment_and_loan:
            "Plan recurring investments, compare fixed deposits, and simulate amortized loan schedules.".to_string(),
        tax_estimator:
            "Estimate YA tax bands, common reliefs, and possible rebates based on residency.".to_string(),
    }
}
