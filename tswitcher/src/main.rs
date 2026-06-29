use clap::{Args, Parser, Subcommand};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::symlink;

#[derive(Parser)]
#[command(name = "tswitcher")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Switch(SwitchArgs),
    Init,
}

#[derive(Args)]
pub struct SwitchArgs {
    #[arg(short, long)]
    theme: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Switch(args) => handle_switch(args)?,
        Commands::Init => handle_init()?,
    }

    Ok(())
}

fn handle_init() -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = dirs::config_dir().ok_or("Could not find the user config directory")?;

    let base_dir = config_dir.join("tswitcher").join("themes");

    if !base_dir.exists() {
        fs::create_dir_all(base_dir)?;
        println!("Initialized tswitcher directory structure.");
    } else {
        println!("tswitcher directory already initialized.");
    }

    Ok(())
}

fn handle_switch(args: &SwitchArgs) -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = dirs::config_dir().ok_or("Could not find the user config directory")?;

    // Init theme dir
    let theme_base_dir = config_dir
        .join("tswitcher")
        .join("themes")
        .join(&args.theme);

    if !theme_base_dir.exists() {
        eprintln!(
            "Error: Theme '{}' does not exist at {:?}",
            args.theme, theme_base_dir
        );
        std::process::exit(1);
    }

    println!("Switching to theme: {}...", args.theme);

    for entry in fs::read_dir(&theme_base_dir)? {
        let entry = entry?;
        let source_path = entry.path();

        if let Some(component_name) = source_path.file_name() {
            let target_path = config_dir.join(component_name);

            if target_path.exists() || target_path.is_symlink() {
                if target_path.is_dir() && !target_path.is_symlink() {
                    println!(
                        "\n!! Conflict found: {:?} already exists and is a directory.",
                        target_path
                    );
                    print!("Choose an action - [b]ackup, [d]elete, or [c]ancel: ");
                    io::stdout().flush()?;

                    let mut response = String::new();
                    io::stdin().read_line(&mut response)?;
                    let choice = response.trim().to_lowercase();

                    match choice.as_str() {
                        "b" | "backup" => {
                            let backup_path = target_path.with_extension("bak");
                            println!("Backing up existing directory to {:?}", backup_path);

                            if backup_path.exists() {
                                // Safety check so we don't accidentally overwrite an older backup
                                return Err(format!("Backup path {:?} already exists! Aborting to prevent data loss.", backup_path).into());
                            }

                            fs::rename(&target_path, &backup_path)?;
                        }
                        "d" | "delete" => {
                            println!("Deleting existing target: {:?}", target_path);
                            fs::remove_dir_all(&target_path)?;
                        }
                        _ => {
                            println!("Operation cancelled by user.");
                            std::process::exit(0);
                        }
                    }
                } else {
                    // If it's just an old symlink or a regular file, safe to just remove it
                    println!("Removing existing file/symlink: {:?}", target_path);
                    fs::remove_file(&target_path)?;
                }
            }

            println!("Symlinking {:?} -> {:?}", source_path, target_path);
            symlink(&source_path, &target_path)?;
        }
    }

    println!("Successfully switched to {}!", args.theme);
    Ok(())
}
