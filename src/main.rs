use std::error::Error;
use std::path::Path;

use clap::Parser;
use console::{style, Style};
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};

mod cli;
mod config;
mod detect;
mod templates;

use cli::Cli;
use config::LastChoice;
use templates::{build_extends, build_template, write_tsconfig, EXTENDS_INDEX, TEMPLATE_NAMES};

const OUTPUT_PATH: &str = "tsconfig.json";

fn print_banner() {
  let title = " TS Config Generator ";
  let border = "─".repeat(title.chars().count());

  println!("{}", style(format!("┌{}┐", border)).cyan());
  println!("{}{}{}", style("│").cyan(), style(title).yellow().bold(), style("│").cyan());
  println!("{}", style(format!("└{}┘", border)).cyan());
}

fn resolve_template_index(name: &str) -> Option<usize> {
  let normalized = name.trim().to_lowercase();
  TEMPLATE_NAMES.iter().position(|candidate| candidate.to_lowercase() == normalized)
}

/// Decide qual conteúdo gerar, seguindo a prioridade:
/// `--extends` > `--template` > `--auto` > menu interativo (com valor padrão
/// vindo da detecção automática ou da última escolha salva).
fn choose_content(cli: &Cli, last_choice: &LastChoice) -> Result<(String, LastChoice), Box<dyn Error>> {
  if let Some(value) = &cli.extends {
    return Ok((build_extends(value), LastChoice { template: None, extends: Some(value.clone()) }));
  }

  if let Some(name) = &cli.template {
    let index = resolve_template_index(name).filter(|&i| i != EXTENDS_INDEX).ok_or_else(|| {
      format!(
        "Template \"{name}\" não encontrado. Use um dos: {}",
        TEMPLATE_NAMES[..EXTENDS_INDEX].join(", ")
      )
    })?;

    return Ok((
      build_template(index),
      LastChoice { template: Some(TEMPLATE_NAMES[index].to_string()), extends: None },
    ));
  }

  let detected = detect::detect_template(&TEMPLATE_NAMES);

  if cli.auto {
    let index = detected.ok_or("Não foi possível detectar o ambiente do projeto automaticamente.")?;
    println!(
      "{} {}",
      style("Detectado automaticamente:").dim(),
      style(TEMPLATE_NAMES[index]).green()
    );

    return Ok((
      build_template(index),
      LastChoice { template: Some(TEMPLATE_NAMES[index].to_string()), extends: None },
    ));
  }

  let theme = ColorfulTheme { values_style: Style::new().yellow().dim(), ..ColorfulTheme::default() };

  let default_index =
    detected.or_else(|| last_choice.template.as_deref().and_then(resolve_template_index)).unwrap_or(0);

  let selection = Select::with_theme(&theme)
    .with_prompt("Escolha um template")
    .default(default_index)
    .items(&TEMPLATE_NAMES)
    .interact()?;

  if selection == EXTENDS_INDEX {
    let default_value = last_choice.extends.clone().unwrap_or_default();
    let value: String = Input::with_theme(&theme)
      .with_prompt("Pacote ou caminho para o extends (ex: @tsconfig/node20/tsconfig.json)")
      .with_initial_text(default_value)
      .interact_text()?;

    return Ok((build_extends(&value), LastChoice { template: None, extends: Some(value) }));
  }

  Ok((
    build_template(selection),
    LastChoice { template: Some(TEMPLATE_NAMES[selection].to_string()), extends: None },
  ))
}

enum Outcome {
  Written,
  DryRun,
  Cancelled,
}

fn run(cli: Cli) -> Result<Outcome, Box<dyn Error>> {
  print_banner();

  let last_choice = config::load_last_choice();
  let (content, new_choice) = choose_content(&cli, &last_choice)?;

  config::save_last_choice(&new_choice);

  if cli.dry_run {
    println!("\n{}", style(&content).blue());
    return Ok(Outcome::DryRun);
  }

  if !cli.yes {
    println!("\n{}", style("Preview do tsconfig.json:").bold());
    println!("{}\n", style(&content).blue());

    let prompt = if Path::new(OUTPUT_PATH).exists() {
      format!("{} já existe. Deseja sobrescrever?", OUTPUT_PATH)
    } else {
      format!("Confirma a criação de {}?", OUTPUT_PATH)
    };

    let confirmed = Confirm::new().with_prompt(prompt).default(false).interact()?;

    if !confirmed {
      return Ok(Outcome::Cancelled);
    }
  }

  write_tsconfig(&content, OUTPUT_PATH)?;
  Ok(Outcome::Written)
}

fn main() {
  let cli = Cli::parse();

  match run(cli) {
    Ok(Outcome::Written) => println!("Gerado {} com sucesso!", style(OUTPUT_PATH).blue()),
    Ok(Outcome::DryRun) => {}
    Ok(Outcome::Cancelled) => println!("Operação cancelada."),
    Err(err) => eprintln!("erro: {err}"),
  }
}
