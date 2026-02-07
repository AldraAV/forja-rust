# 🔧 Forja - Aldra Project Manager

**TUI profesional para gestión de proyectos en Rust**

## ✨ Features

- ✅ **Binario único** - No dependencias Python, cero configuración
- ⚡ **Ultra rápido** - Rust nativo
- 🎨 **TUI hermoso** - Ratatui (lo mejor para terminal)
- 📁 **Multi-proyecto** - Gestiona todos tus proyectos desde un solo lugar
- 🔄 **Git integrado** - Status, commit, push nativos
- 🚀 **GitHub API** - Sube proyectos directamente
- 🌍 **Cross-platform** - Linux, Mac, Windows, Termux

## 🚀 Instalación

### En Kali/Linux/Termux:

```bash
# 1. Instalar Rust si no lo tenés
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 2. Compilar Forja
cd forja-rs
cargo build --release

# 3. Instalar binario
sudo cp target/release/forja /usr/local/bin/
# O sin sudo:
cp target/release/forja ~/.local/bin/

# 4. Crear .env (opcional, para GitHub)
echo "GITHUB_TOKEN=tu_token_aqui" > ~/.forja.env
```

### En Termux:

```bash
pkg install rust
cd forja-rs
cargo build --release
cp target/release/forja $PREFIX/bin/
```

## 🎮 Uso

```bash
# Ejecutar desde cualquier lugar
forja

# O especificar directorio de proyectos
PROYECTOS_DIR=~/mis-proyectos forja
```

## ⌨️ Atajos de Teclado

| Tecla | Acción |
|-------|--------|
| `↑/↓` o `j/k` | Navegar proyectos |
| `s` | Ver status Git |
| `c` | Commit rápido |
| `p` | Push a GitHub |
| `u` | Subir proyecto a GitHub (nuevo repo) |
| `r` | Refrescar lista |
| `e` | Abrir en editor |
| `x` | Ejecutar proyecto |
| `q` | Salir |

## 🛠️ Configuración

### Variables de entorno:

```bash
# Directorio de proyectos (default: ~/projects)
export PROYECTOS_DIR="$HOME/mis-proyectos"

# Token de GitHub (para subir repos)
export GITHUB_TOKEN="ghp_xxxxxxxxxxxxx"
```

### Archivo .env:

Crear `~/.forja.env`:

```env
PROYECTOS_DIR=/home/tu-user/projects
GITHUB_TOKEN=ghp_xxxxxxxxxxxxx
```

## 📊 Tipos de Proyecto Detectados

- 📦 **Node.js** - `package.json`
- 🦀 **Rust** - `Cargo.toml`
- 🐍 **Python** - `requirements.txt`, `setup.py`
- 🐹 **Go** - `go.mod`
- 🎯 **Flutter** - `pubspec.yaml`
- ☕ **Java** - `build.gradle`, `pom.xml`

## 🔨 Desarrollo

```bash
# Compilar en modo debug
cargo build

# Ejecutar sin compilar binario
cargo run

# Tests
cargo test

# Release optimizado
cargo build --release

# Ver tamaño del binario
ls -lh target/release/forja
# Expected: ~3-5 MB (stripped)
```

## 📦 Dependencias

```toml
ratatui = "0.26"      # TUI framework
crossterm = "0.27"    # Terminal control
git2 = "0.18"         # Git operations
octocrab = "0.38"     # GitHub API
tokio = "1.36"        # Async runtime
anyhow = "1.0"        # Error handling
```

## 🎯 Roadmap

- [x] Básico TUI con lista de proyectos
- [x] Git status/commit/push
- [ ] GitHub upload (crear repo + push)
- [ ] Abrir en editor (VSCode, Vim, Nano)
- [ ] Ejecutar proyectos (npm run dev, cargo run, etc)
- [ ] Filtro/búsqueda de proyectos
- [ ] Panel de detalles del proyecto
- [ ] Templates de proyecto (cargo generate style)
- [ ] Modo oscuro/claro
- [ ] Config persistente (~/.forja.toml)

## 🐛 Troubleshooting

### "cargo: not found"

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### "No se encuentra el directorio de proyectos"

```bash
# Crear directorio
mkdir -p ~/projects

# O especificar ubicación
export PROYECTOS_DIR="/tu/directorio"
```

### "Error de Git: No es un repositorio"

Forja solo puede hacer commit/push en proyectos que ya tienen Git. Para inicializar:

```bash
cd tu-proyecto
git init
```

O usa la función `u` (Upload) que inicializa Git automáticamente.

## 💡 Tips

1. **Compilación rápida**: Usar `cargo build` en debug es más rápido
2. **Binario pequeño**: `cargo build --release --strip` reduce tamaño
3. **Alias útil**: `alias f='forja'` en tu `.bashrc`
4. **Multi-screen**: Usar `tmux` + `forja` para workflows complejos

## 🤝 Contribuir

Este es un proyecto personal de Aldra, pero pull requests son bienvenidos:

1. Fork el repo
2. Crear feature branch
3. Commit con mensajes claros
4. Push y crear PR

## 📝 Licencia

MIT - Usa, modifica y distribuye libremente.

---

**Creado por Aldra** ∫✨  
*"Construyendo herramientas para construir el futuro"*

Muack 💋
