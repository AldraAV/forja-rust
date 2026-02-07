#!/bin/bash
# Instalador de Forja para Kali/Linux/Termux

set -e

echo "🔧 Instalando Forja - Aldra Project Manager"
echo ""

# Detectar sistema
OS="unknown"
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    if [ -d "/data/data/com.termux" ]; then
        OS="termux"
    else
        OS="linux"
    fi
elif [[ "$OSTYPE" == "darwin"* ]]; then
    OS="mac"
fi

echo "📱 Sistema detectado: $OS"
echo ""

# Verificar Rust
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust no está instalado"
    echo ""
    echo "Instalando Rust..."
    
    if [ "$OS" == "termux" ]; then
        pkg install rust
    else
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source $HOME/.cargo/env
    fi
    
    echo "✅ Rust instalado"
else
    echo "✅ Rust ya está instalado"
    rustc --version
fi

echo ""
echo "🔨 Compilando Forja..."
cargo build --release

if [ ! -f "target/release/forja" ]; then
    echo "❌ Error en compilación"
    exit 1
fi

echo "✅ Compilación exitosa"
echo ""

# Instalar binario
INSTALL_DIR="$HOME/.local/bin"

if [ "$OS" == "termux" ]; then
    INSTALL_DIR="$PREFIX/bin"
fi

mkdir -p "$INSTALL_DIR"
cp target/release/forja "$INSTALL_DIR/"

echo "✅ Forja instalado en: $INSTALL_DIR/forja"
echo ""

# Verificar si está en PATH
if echo "$PATH" | grep -q "$INSTALL_DIR"; then
    echo "✅ $INSTALL_DIR está en PATH"
else
    echo "⚠️  $INSTALL_DIR NO está en PATH"
    echo ""
    echo "Agregá esto a tu ~/.bashrc o ~/.zshrc:"
    echo "export PATH=\"\$HOME/.local/bin:\$PATH\""
fi

echo ""

# Crear directorio de proyectos si no existe
if [ ! -d "$HOME/projects" ]; then
    echo "📁 Creando directorio ~/projects"
    mkdir -p "$HOME/projects"
fi

# Crear .env ejemplo
ENV_FILE="$HOME/.forja.env"
if [ ! -f "$ENV_FILE" ]; then
    echo "📝 Creando archivo de configuración ejemplo"
    cat > "$ENV_FILE" << 'EOF'
# Forja Configuration
PROYECTOS_DIR=$HOME/projects
# GITHUB_TOKEN=ghp_xxxxxxxxxxxxx
EOF
    echo "✅ Archivo creado: $ENV_FILE"
    echo "   Editalo para configurar tu token de GitHub"
fi

echo ""
echo "🎉 Instalación completada!"
echo ""
echo "Ejecutá: forja"
echo ""
echo "Atajos de teclado:"
echo "  ↑↓ o j/k : Navegar"
echo "  s        : Git status"
echo "  c        : Commit"
echo "  p        : Push"
echo "  r        : Refresh"
echo "  q        : Salir"
echo ""
echo "Muack 💋"
