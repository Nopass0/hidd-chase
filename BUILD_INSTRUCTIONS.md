# Инструкции по сборке релизных версий

## Требования

Для сборки приложения необходимо установить следующие зависимости:

### Linux

```bash
# Debian/Ubuntu
sudo apt-get update
sudo apt-get install -y \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev \
    build-essential \
    pkg-config

# Fedora/RedHat
sudo dnf install -y \
    gtk3-devel \
    webkit2gtk4.1-devel \
    libsoup3-devel \
    javascriptcoregtk4.1-devel \
    gcc \
    pkg-config
```

### Windows

Для кросс-компиляции из Linux:
```bash
cargo install cross
```

## Сборка

### 1. Автоматическая сборка (рекомендуется)

Используйте существующий скрипт build.ts:
```bash
bun run build.ts
```
Введите URL при запросе.

### 2. Ручная сборка

#### Linux
```bash
cargo build --release
cp target/release/hidd release_build/linux-x64/
```

#### Windows (кросс-компиляция из Linux)
```bash
cross build --release --target x86_64-pc-windows-msvc
cp target/x86_64-pc-windows-msvc/release/hidd.exe release_build/windows-x64/
```

### 3. Сборка через Docker (без установки зависимостей)

```bash
# Для Linux
docker build -t hidd-linux -f Dockerfile.linux .
docker run --rm -v $(pwd)/release_build:/output hidd-linux

# Для Windows используйте cross как описано выше
```

## Результат

Готовые бинарные файлы будут находиться в:
- `release_build/linux-x64/hidd` - для Linux
- `release_build/windows-x64/hidd.exe` - для Windows

## Примечания

1. URL для WebView задается в `src/main.rs` на строке 82
2. Для macOS требуется собирать на macOS системе
3. При использовании Docker не требуется установка системных зависимостей