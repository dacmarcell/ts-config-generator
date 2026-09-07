use serde_json::Value;
use std::fs;
use std::path::Path;

/// Tenta identificar o template mais adequado olhando arquivos do projeto atual
/// (lockfiles, configs de framework e o `package.json`).
pub fn detect_template(names: &[&str]) -> Option<usize> {
  if Path::new("bun.lockb").exists() || Path::new("bun.lock").exists() {
    return find(names, "Bun");
  }

  if Path::new("deno.json").exists() || Path::new("deno.jsonc").exists() {
    return find(names, "Deno");
  }

  let package_json = fs::read_to_string("package.json").ok()?;
  let package: Value = serde_json::from_str(&package_json).ok()?;

  let has_dependency = |name: &str| {
    ["dependencies", "devDependencies"]
      .iter()
      .any(|section| package.get(section).and_then(|deps| deps.get(name)).is_some())
  };

  if has_dependency("next") {
    return find(names, "Next.js");
  }

  if has_dependency("vite") && (has_dependency("react") || has_dependency("react-dom")) {
    return find(names, "React (Vite)");
  }

  if let Some(node_version) = package
    .get("engines")
    .and_then(|engines| engines.get("node"))
    .and_then(|value| value.as_str())
  {
    let major: String = node_version.chars().filter(|c| c.is_ascii_digit()).take(2).collect();
    return match major.as_str() {
      "21" => find(names, "Node 21"),
      "20" => find(names, "Node 20"),
      "19" => find(names, "Node 19"),
      _ => None,
    };
  }

  None
}

fn find(names: &[&str], target: &str) -> Option<usize> {
  names.iter().position(|&name| name == target)
}
