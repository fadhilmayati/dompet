use clap::Args;
use clap::CommandFactory;
use clap::Parser;
use clap::Subcommand;
use clap_complete::Shell;
use clap_complete::generate;
use codex_common::CliConfigOverrides;
use dompet_cli::DompetConfig;
use dompet_cli::SYSTEM_PROMPT;
use dompet_cli::finance_tools_overview;
use dompet_cli::load_config;
use owo_colors::OwoColorize;
use std::io::Write;
use std::process::Command;

#[derive(Debug, Parser)]
#[clap(
    author,
    version,
    about = "Dompet: Malaysian personal finance agent CLI",
    bin_name = "dompet",
    override_usage = "dompet [OPTIONS] <COMMAND> [ARGS]"
)]
struct DompetCli {
    #[clap(flatten)]
    pub config_overrides: CliConfigOverrides,

    #[clap(subcommand)]
    pub command: Option<CommandKind>,
}

#[derive(Debug, Subcommand)]
enum CommandKind {
    /// Ask Dompet for guidance with a natural language question.
    Advice(AdviceCommand),

    /// Run finance calculations such as EPF, loans, or investments.
    Calculate(CalculationCommand),

    /// View available finance tools and placeholders.
    Tools,

    /// Generate shell completion scripts.
    Completion(CompletionCommand),
}

#[derive(Debug, Args)]
struct AdviceCommand {
    /// Finance question to route through the LLM.
    pub query: String,

    /// Override the model Dompet should use for this request.
    #[arg(long, value_name = "MODEL")]
    pub model: Option<String>,
}

#[derive(Debug, Args)]
struct CompletionCommand {
    /// Shell to generate completions for
    #[clap(value_enum, default_value_t = Shell::Bash)]
    shell: Shell,
}

#[derive(Debug, Subcommand)]
enum CalculationCommand {
    /// Calculate statutory EPF contributions for a monthly income.
    Epf(EpfArgs),

    /// Estimate monthly repayments for a standard amortized loan.
    Loan(LoanArgs),

    /// Project compounded savings for a recurring investment.
    Investment(InvestmentArgs),

    /// Roughly estimate tax owed after deductions.
    Tax(TaxArgs),
}

#[derive(Debug, Args)]
struct EpfArgs {
    /// Monthly taxable income.
    #[arg(long)]
    income: f64,

    /// Optional voluntary contribution to include.
    #[arg(long, default_value_t = 0.0)]
    voluntary: f64,
}

#[derive(Debug, Args)]
struct LoanArgs {
    /// Principal amount.
    #[arg(long)]
    amount: f64,

    /// Annual interest rate (e.g. 3.5 for 3.5%).
    #[arg(long)]
    rate: f64,

    /// Loan tenure in years.
    #[arg(long)]
    years: u32,
}

#[derive(Debug, Args)]
struct InvestmentArgs {
    /// Initial deposit.
    #[arg(long)]
    principal: f64,

    /// Monthly top up amount.
    #[arg(long)]
    monthly: f64,

    /// Expected annual return (e.g. 5 for 5%).
    #[arg(long)]
    rate: f64,

    /// Duration in years.
    #[arg(long)]
    years: u32,
}

#[derive(Debug, Args)]
struct TaxArgs {
    /// Annual chargeable income before reliefs.
    #[arg(long)]
    income: f64,

    /// Total deductions and rebates to apply.
    #[arg(long, default_value_t = 0.0)]
    deductions: f64,
}

fn main() -> anyhow::Result<()> {
    let cli = DompetCli::parse();
    let config = load_config(&cli.config_overrides)?;

    match cli.command.unwrap_or(CommandKind::Tools) {
        CommandKind::Advice(cmd) => run_advice(cmd, &config)?,
        CommandKind::Calculate(cmd) => run_calculation(cmd)?,
        CommandKind::Tools => print_tooling(&config),
        CommandKind::Completion(cmd) => generate_completion(cmd)?,
    }

    Ok(())
}

fn run_advice(cmd: AdviceCommand, config: &DompetConfig) -> anyhow::Result<()> {
    let reasoning = format!(
        "{SYSTEM_PROMPT}.\n\nBank statements directory: {}\nQuestion: {}",
        config.statement_dir, cmd.query
    );
    let model_override = cmd.model.clone();
    let response = call_llm(&reasoning, config, model_override)?;

    println!("{}", "Dompet advice".bold());
    println!("{}", response);
    Ok(())
}

fn run_calculation(cmd: CalculationCommand) -> anyhow::Result<()> {
    match cmd {
        CalculationCommand::Epf(args) => {
            let employee = args.income * 0.11;
            let employer = args.income * 0.13;
            let total = employee + employer + args.voluntary;
            println!("{}", "EPF contribution estimate".bold());
            println!("Employee: RM{:.2}", employee);
            println!("Employer: RM{:.2}", employer);
            if args.voluntary > 0.0 {
                println!("Voluntary: RM{:.2}", args.voluntary);
            }
            println!("Total monthly savings: RM{:.2}", total);
        }
        CalculationCommand::Loan(args) => {
            let monthly_rate = args.rate / 100.0 / 12.0;
            let months = args.years * 12;
            let payment = if monthly_rate == 0.0 {
                args.amount / months as f64
            } else {
                let numerator =
                    args.amount * monthly_rate * (1.0 + monthly_rate).powi(months as i32);
                let denominator = (1.0 + monthly_rate).powi(months as i32) - 1.0;
                numerator / denominator
            };
            println!("{}", "Loan repayment".bold());
            println!("Monthly payment: RM{:.2}", payment);
            println!("Total payable: RM{:.2}", payment * months as f64);
        }
        CalculationCommand::Investment(args) => {
            let months = args.years * 12;
            let monthly_rate = args.rate / 100.0 / 12.0;
            let mut balance = args.principal;
            for _ in 0..months {
                balance = balance * (1.0 + monthly_rate) + args.monthly;
            }
            println!("{}", "Investment projection".bold());
            println!(
                "Projected value after {} years: RM{:.2}",
                args.years, balance
            );
        }
        CalculationCommand::Tax(args) => {
            let chargeable = (args.income - args.deductions).max(0.0);
            let estimated_rate = if chargeable < 50000.0 {
                0.03
            } else if chargeable < 100000.0 {
                0.11
            } else if chargeable < 250000.0 {
                0.19
            } else {
                0.25
            };
            let estimated_tax = chargeable * estimated_rate;
            println!("{}", "Tax estimator".bold());
            println!("Chargeable income after deductions: RM{:.2}", chargeable);
            println!("Applied effective rate: {:.1}%", estimated_rate * 100.0);
            println!("Estimated tax: RM{:.2}", estimated_tax);
            println!(
                "Note: include rebates such as lifestyle, EPF/insurance, and zakat where applicable."
            );
        }
    }
    Ok(())
}

fn print_tooling(config: &DompetConfig) {
    let overview = finance_tools_overview();
    println!("{}", "Dompet finance tools".bold());
    println!("System prompt: {}", config.system_prompt);
    println!("Statements stored at: {}", config.statement_dir);
    println!("\nAvailable calculators (placeholders ready for richer tooling):");
    println!("  • EPF: {}", overview.epf_calculator);
    println!("  • Investment/Loan: {}", overview.investment_and_loan);
    println!("  • Tax: {}", overview.tax_estimator);
    println!("\nUse `dompet advice <question>` to route reasoning to your local model.");
}

fn generate_completion(cmd: CompletionCommand) -> anyhow::Result<()> {
    let mut cli = DompetCli::command();
    let bin_name = cli.get_name().to_string();
    let mut stdout = std::io::stdout();
    generate(cmd.shell, &mut cli, bin_name, &mut stdout);
    stdout.flush()?;
    Ok(())
}

fn call_llm(
    prompt: &str,
    config: &DompetConfig,
    model_override: Option<String>,
) -> anyhow::Result<String> {
    let model = model_override.unwrap_or_else(|| config.model.clone());
    let mut cmd = Command::new("ollama");
    cmd.arg("run").arg(&model).arg(prompt);

    match cmd.output() {
        Ok(output) if output.status.success() => {
            let content = String::from_utf8_lossy(&output.stdout).to_string();
            Ok(content.trim().to_string())
        }
        _ => Ok(format!(
            "(local model unavailable) {} Respond with concise Malaysian-focused guidance.",
            prompt
        )),
    }
}
