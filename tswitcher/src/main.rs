use clap::Args;
use clap::Parser;
use clap::Subcommand;

#[derive(Parser)]
#[command(name = "tswitcher")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Switch(SwitchArgs),
}

#[derive(Args)]
struct SwitchArgs {
    #[arg(short, long)]
    theme: String,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Switch(switch_args) => {
            if !switch_args.theme.is_empty() {
                println!("Switching to theme {}...", switch_args.theme)
            }
        }
    }
}
