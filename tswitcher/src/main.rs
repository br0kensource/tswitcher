use clap::{Args, Parser, Subcommand};
use std::fs;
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
}

#[derive(Args)]
struct SwitchArgs {
    #[arg(short, long)]
    theme: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Switch(switch_args) => {
            let config_dir =
                dirs::config_dir().ok_or("Could not find the user config directory")?;

            // Define where themes are (.config/tswitcher/themes)
            let theme_base_dir = config_dir
                .join("tswitcher")
                .join("themes")
                .join(&switch_args.theme);

            if !theme_base_dir.exists() {
                eprintln!(
                    "Error: Theme '{}' does not exist at {:?}",
                    switch_args.theme, theme_base_dir
                );
                std::process::exit(1);
            }

            println!("Switching to theme: {}...", switch_args.theme);

            for entry in fs::read_dir(&theme_base_dir)? {
                let entry = entry?;
                let source_path = entry.path();

                // Get name of component in theme dir
                if let Some(component_name) = source_path.file_name() {
                    // Define symlink target
                    let target_path = config_dir.join(component_name);

                    // If symlink already exists, remove and recreate with new theme
                    if target_path.exists() || target_path.is_symlink() {
                        println!("Removing existing target: {:?}", target_path);

                        if target_path.is_dir() && !target_path.is_symlink() {
                            fs::remove_dir_all(&target_path)?;
                        } else {
                            fs::remove_file(&target_path)?;
                        }
                    }

                    // Create symlink
                    println!("Symlinking {:?} -> {:?}", source_path, target_path);
                    symlink(&source_path, &target_path)?;
                }
            }

            println!("Successfully switched to {}!", switch_args.theme);
        }
    }

    Ok(())
}
