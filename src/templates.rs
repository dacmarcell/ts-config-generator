use std::fs::File;
use std::io::Result;
use std::io::Write;

pub const TEMPLATE_NAMES: [&str; 10] = [
  "Recommended",
  "Node 21",
  "Node 20",
  "Node 19",
  "Bun",
  "React (Vite)",
  "Next.js",
  "Deno",
  "Biblioteca (npm)",
  "Extends (pacote externo)",
];

/// Índice reservado ao fluxo de "extends", que não vem de um template fixo.
pub const EXTENDS_INDEX: usize = TEMPLATE_NAMES.len() - 1;

const TEMPLATES: [&str; 9] = [
  r#"{
    "compilerOptions": {
      "target": "es2016",
      "module": "commonjs",
      "esModuleInterop": true,
      "forceConsistentCasingInFileNames": true,
      "strict": true,
      "skipLibCheck": true
    },
    "$schema": "https://json.schemastore.org/tsconfig"
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "_version": "21.0.0",
    "compilerOptions": {
      "lib": ["es2023"],
      "module": "node16",
      "target": "es2022",
      "strict": true,
      "esModuleInterop": true,
      "skipLibCheck": true,
      "moduleResolution": "node16"
    }
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "_version": "20.1.0",
    "compilerOptions": {
      "lib": ["es2023"],
      "module": "node16",
      "target": "es2022",
      "strict": true,
      "esModuleInterop": true,
      "skipLibCheck": true,
      "moduleResolution": "node16"
    }
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "_version": "19.1.0",
    "compilerOptions": {
      "lib": ["es2023"],
      "module": "node16",
      "target": "es2022",
      "strict": true,
      "esModuleInterop": true,
      "skipLibCheck": true,
      "moduleResolution": "node16"
    }
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "docs": "https://bun.sh/docs/typescript",

    "compilerOptions": {
      "lib": ["ESNext"],
      "target": "ESNext",
      "module": "ESNext",
      "moduleDetection": "force",
      "jsx": "react-jsx",
      "allowJs": true,

      "moduleResolution": "bundler",
      "allowImportingTsExtensions": true,
      "verbatimModuleSyntax": true,
      "noEmit": true,

      "strict": true,
      "skipLibCheck": true,
      "noFallthroughCasesInSwitch": true,

      "noUnusedLocals": true,
      "noUnusedParameters": true,
      "noPropertyAccessFromIndexSignature": true
    }
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "compilerOptions": {
      "target": "ES2020",
      "useDefineForClassFields": true,
      "lib": ["ES2020", "DOM", "DOM.Iterable"],
      "module": "ESNext",
      "skipLibCheck": true,

      "moduleResolution": "bundler",
      "allowImportingTsExtensions": true,
      "isolatedModules": true,
      "moduleDetection": "force",
      "noEmit": true,
      "jsx": "react-jsx",

      "strict": true,
      "noUnusedLocals": true,
      "noUnusedParameters": true,
      "noFallthroughCasesInSwitch": true
    },
    "include": ["src"]
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "compilerOptions": {
      "target": "ES2017",
      "lib": ["dom", "dom.iterable", "esnext"],
      "allowJs": true,
      "skipLibCheck": true,
      "strict": true,
      "noEmit": true,
      "esModuleInterop": true,
      "module": "esnext",
      "moduleResolution": "bundler",
      "resolveJsonModule": true,
      "isolatedModules": true,
      "jsx": "preserve",
      "incremental": true,
      "plugins": [{ "name": "next" }]
    },
    "include": ["next-env.d.ts", "**/*.ts", "**/*.tsx", ".next/types/**/*.ts"],
    "exclude": ["node_modules"]
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "compilerOptions": {
      "target": "ESNext",
      "module": "ESNext",
      "lib": ["deno.window"],
      "strict": true,
      "allowJs": true,
      "moduleDetection": "force",
      "skipLibCheck": true
    }
  }"#,
  r#"{
    "$schema": "https://json.schemastore.org/tsconfig",
    "compilerOptions": {
      "target": "ES2020",
      "module": "commonjs",
      "lib": ["ES2020"],
      "declaration": true,
      "declarationMap": true,
      "sourceMap": true,
      "outDir": "dist",
      "strict": true,
      "esModuleInterop": true,
      "skipLibCheck": true,
      "forceConsistentCasingInFileNames": true
    },
    "include": ["src"],
    "exclude": ["dist", "node_modules", "**/*.test.ts"]
  }"#,
];

pub fn build_template(index: usize) -> String {
  TEMPLATES[index].to_string()
}

pub fn build_extends(value: &str) -> String {
  let escaped = serde_json::to_string(value).expect("serializar uma string nunca falha");
  format!(
    "{{\n  \"$schema\": \"https://json.schemastore.org/tsconfig\",\n  \"extends\": {escaped}\n}}\n"
  )
}

pub fn write_tsconfig(content: &str, path: &str) -> Result<()> {
  let mut file = File::create(path)?;
  file.write_all(content.as_bytes())?;
  Ok(())
}
