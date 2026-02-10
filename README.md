# Forja (Rust Edition)

**Forja** es un gestor de proyectos TUI (Terminal User Interface) escrito en Rust. Diseñado para ser rápido, eficiente y visualmente atractivo.

## 🚀 Características
- Listado de proyectos.
- Integración con Git y GitHub.
- Interfaz basada en `ratatui`.

## 🛠️ Compilación en Termux (Android)

Para correr Forja en tu dispositivo Android usando Termux:

1.  **Instalar dependencias**:
    ```bash
    pkg update && pkg upgrade
    pkg install rust git pkg-config openssl
    ```

2.  **Clonar el repo (si no lo tienes)**:
    ```bash
    git clone https://github.com/AldraAV/forja-rust.git
    cd forja-rust
    ```

3.  **Ejecutar**:
    ```bash
    cargo run
    ```

## 📦 Estructura
- `src/`: Código fuente Rust.
- `Cargo.toml`: Definición de dependencias.
