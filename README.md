# TS Config Generator

Bem-vindo ao **TS Config Generator**! Este repositório contém uma ferramenta de linha de comando simples e poderosa, feita para gerar arquivos `tsconfig.json` rapidamente, adaptados a diferentes ambientes e configurações de projeto.

## Funcionalidades

- **CLI interativa**: menu colorido e intuitivo para escolher o template de `tsconfig.json` desejado.
- **Múltiplos templates**: escolha entre vários templates prontos, incluindo:
  - Recommended
  - Node 21
  - Node 20
  - Node 19
  - Bun
  - React (Vite)
  - Next.js
  - Deno
  - Biblioteca (npm)
- **Extends de pacote externo**: em vez de um template fixo, gere um `tsconfig.json` mínimo que apenas estende um pacote ou arquivo externo (ex: `@tsconfig/node20/tsconfig.json`).
- **Detecção automática**: a ferramenta analisa o diretório atual (lockfiles, `package.json`, dependências) e já sugere o template mais provável como padrão no menu — ou usa a detecção diretamente com `--auto`.
- **Preview antes de gravar**: o conteúdo do `tsconfig.json` é exibido colorido no terminal antes de qualquer escrita em disco, para você conferir antes de confirmar.
- **Proteção contra sobrescrita**: se já existir um `tsconfig.json` no diretório, a ferramenta avisa e pede confirmação explícita antes de sobrescrever.
- **Lembra a última escolha**: o último template (ou valor de `extends`) usado fica salvo e volta pré-selecionado como padrão na próxima execução.
- **Modo `--dry-run`**: mostra o resultado no terminal sem criar ou alterar nenhum arquivo.
- **Flags de linha de comando**: rode de forma totalmente não interativa em scripts e pipelines de CI.
- **Banner colorido**: uma mensagem de boas-vindas estilizada ao iniciar a ferramenta.

## Instalação

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) instalado (inclui o `cargo`)

### Compilando a partir do código-fonte

Clone o repositório e entre no diretório:

```bash
git clone https://github.com/dacmarcell/ts-config-generator.git
cd ts-config-generator
```

Compile em modo release:

```bash
cargo build --release
```

O executável ficará disponível em `target/release/ts-config-generator` (ou `ts-config-generator.exe` no Windows).

Você também pode instalar o binário diretamente no seu `PATH` local:

```bash
cargo install --path .
```

## Uso

### Modo interativo

Basta rodar o executável sem argumentos. Um menu interativo vai listar os templates disponíveis, com o item mais provável (detectado automaticamente ou usado da última vez) já pré-selecionado:

```bash
ts-config-generator
```

Antes de gravar o arquivo, a ferramenta mostra um preview do JSON gerado e pede confirmação. Se já existir um `tsconfig.json` no diretório, a confirmação deixa claro que ele será sobrescrito.

### Flags disponíveis

| Flag | Atalho | Descrição |
| --- | --- | --- |
| `--template <nome>` | `-t` | Usa o template informado diretamente, pulando o menu interativo. Ex: `--template "Node 20"`. |
| `--extends <valor>` | `-e` | Gera um `tsconfig.json` com `"extends"` apontando para o pacote/arquivo informado, em vez de usar um template fixo. |
| `--auto` | `-a` | Usa o template detectado automaticamente no projeto atual, sem exibir o menu. |
| `--yes` | `-y` | Não pede confirmação: aceita o preview e sobrescreve o arquivo existente automaticamente. |
| `--dry-run` | — | Apenas imprime o `tsconfig.json` resultante no terminal, sem criar nem sobrescrever nenhum arquivo. |
| `--help` | `-h` | Mostra a ajuda com todas as opções disponíveis. |
| `--version` | `-V` | Mostra a versão da ferramenta. |

A prioridade entre as flags, quando combinadas, é: `--extends` > `--template` > `--auto` > menu interativo.

### Exemplos

Gerar um `tsconfig.json` para Node 20, sem interação, sobrescrevendo se já existir:

```bash
ts-config-generator --template "Node 20" --yes
```

Gerar um `tsconfig.json` que estende um preset externo:

```bash
ts-config-generator --extends "@tsconfig/node20/tsconfig.json" --yes
```

Deixar a ferramenta detectar o ambiente do projeto (framework, versão do Node, etc.) e gerar automaticamente:

```bash
ts-config-generator --auto --yes
```

Conferir o resultado sem tocar em nenhum arquivo (útil para revisar antes de aplicar, ou redirecionar a saída):

```bash
ts-config-generator --template "Bun" --dry-run
```

### Como funciona a detecção automática

Ao rodar sem `--template`/`--extends`, a ferramenta verifica, nesta ordem, no diretório atual:

1. **`bun.lockb` ou `bun.lock`** → sugere o template **Bun**.
2. **`deno.json` ou `deno.jsonc`** → sugere o template **Deno**.
3. **`package.json`**:
   - dependência `next` → sugere **Next.js**.
   - dependência `vite` junto com `react` ou `react-dom` → sugere **React (Vite)**.
   - campo `engines.node` compatível com `19`, `20` ou `21` → sugere o template Node correspondente.

Se nada for encontrado, a ferramenta cai de volta para a última escolha salva ou, na ausência dela, para o template `Recommended`.

### Onde fica salva a última escolha

A preferência é salva em um arquivo `config.json`, no diretório de configuração padrão do sistema operacional:

- **Windows**: `%APPDATA%\ts-config-generator\config.json`
- **Linux**: `~/.config/ts-config-generator/config.json`
- **macOS**: `~/Library/Application Support/ts-config-generator/config.json`

## Estrutura do projeto

```
src/
├── main.rs        # Orquestra o fluxo: banner, menu, preview, confirmação e escrita do arquivo
├── cli.rs         # Definição das flags de linha de comando (clap)
├── config.rs      # Leitura/escrita da última escolha do usuário
├── detect.rs       # Heurísticas de detecção automática do ambiente do projeto
└── templates.rs   # Templates de tsconfig.json e geração do conteúdo final
```

## Dependências

- [`clap`](https://crates.io/crates/clap) — parsing das flags de linha de comando.
- [`dialoguer`](https://crates.io/crates/dialoguer) — menus e prompts interativos.
- [`console`](https://crates.io/crates/console) — estilização e cores no terminal.
- [`serde`](https://crates.io/crates/serde) / [`serde_json`](https://crates.io/crates/serde_json) — leitura do `package.json` e persistência da última escolha.
- [`dirs`](https://crates.io/crates/dirs) — localização do diretório de configuração do usuário, de forma multiplataforma.

## Contribuindo

Contribuições são bem-vindas! Sinta-se à vontade para abrir uma *issue* ou enviar um *pull request* com melhorias, novos templates ou correções.

## Licença

Este projeto ainda não define uma licença formal (`LICENSE` / campo `license` no `Cargo.toml`). Se você pretende reutilizar ou distribuir o código, adicione uma licença antes.
