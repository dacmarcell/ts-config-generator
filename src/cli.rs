use clap::Parser;

#[derive(Parser, Debug)]
#[command(
  name = "ts-config-generator",
  version,
  about = "Gerador interativo de tsconfig.json"
)]
pub struct Cli {
  /// Nome do template a ser usado, pulando o menu interativo (ex: "Node 20", "Bun")
  #[arg(short, long)]
  pub template: Option<String>,

  /// Gera um tsconfig.json com "extends" apontando para um pacote ou arquivo externo
  #[arg(short, long)]
  pub extends: Option<String>,

  /// Não pede confirmação: sobrescreve o arquivo e aceita o preview automaticamente
  #[arg(short, long)]
  pub yes: bool,

  /// Apenas mostra o resultado no terminal, sem criar o arquivo
  #[arg(long)]
  pub dry_run: bool,

  /// Usa o template detectado automaticamente no projeto, sem exibir o menu
  #[arg(short, long)]
  pub auto: bool,
}
