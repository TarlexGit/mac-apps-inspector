# macOS App Architecture Inspector

[![macOS](https://img.shields.io/badge/platform-macOS-lightgrey)](https://www.apple.com/macos/)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

> Сканирует `.app` бандлы и показывает Intel-only приложения до отключения Rosetta.

[English version](README.md)

## Зачем это нужно

Apple постепенно сворачивает поддержку Intel-приложений на Mac с Apple Silicon:

- **Rosetta** доступна до **macOS 27**, но с **macOS 28** большинство Intel-only приложений перестанут работать без замены на **Universal** или **Apple Silicon** сборки.
- [Apple Support — Using Intel-based apps on a Mac with Apple silicon](https://support.apple.com/en-by/102527)

Проверять каждое приложение через **Сведения → Тип** долго. CLI сканирует папки с приложениями, парсит Mach-O заголовки и выводит цветной отчёт.

## Что определяет утилита

| Архитектура | Значение | Действия |
|---|---|---|
| **Universal** | Intel + Apple Silicon | Не требуются |
| **Apple Silicon** | Только ARM64 | Не требуются на Apple Silicon |
| **Intel** | Только x86_64 | Обновить до macOS 28 |
| **Unknown** | Не распознанный Mach-O | Разобраться вручную |

## Режимы сканирования

| Режим | Команда | Охват |
|---|---|---|
| **Shallow** (по умолчанию) | `mac-app-inspector` | Только верхний уровень `/Applications` и `~/Applications` |
| **Deep** | `mac-app-inspector --deep` | Рекурсия + `/System/Applications` + `/Library/Applications` + iOS-обёртки (`WrappedBundle` / `Wrapper/`) |

Флаги: `-d`, `--deep`, `--full` (то же, что deep), `-h`, `--help`.

## Зависимости

- **macOS** 12+
- **Rust** 1.70+ ([rustup](https://rustup.rs/))

**Runtime:** только stdlib, без внешних crates.

## Сборка

```bash
cargo build --release
```

Бинарник: `target/release/mac-app-inspector`

```bash
cargo install --path .
```

## Использование

```bash
# быстрый скан
./target/release/mac-app-inspector

# полный скан — Utilities, системные приложения, iOS-обёртки
./target/release/mac-app-inspector --deep

./target/release/mac-app-inspector --help
```

При разработке:

```bash
cargo run --release
cargo run --release -- --deep
```

### Пример вывода (shallow)

```
╔══════════════════════════════════════════════╗
║   macOS App Architecture Inspector  v0.3.0   ║
╚══════════════════════════════════════════════╝

Scanning /Applications and ~/Applications (top level) …
Tip: use --deep for Utilities, system apps, and iOS wrappers.

◆ Universal (Intel + Apple Silicon)  (21 apps)
──────────────────────────────────────────────────────
    1.  ◆  Safari          Universal
    ...

○ Intel only (x86_64)  (2 apps)
──────────────────────────────────────────────────────
    1.  ○  LegacyApp       Intel

══════════════════════════════════════════════════════
  Summary   34 apps analysed · 0 error(s) · 14.2ms
──────────────────────────────────────────────────────
  ◆ Universal       ████████████░░░░░░░░   21  (61%)
  ● Apple Silicon   ██████░░░░░░░░░░░░░░   11  (32%)
  ○ Intel           █░░░░░░░░░░░░░░░░░░░    2  ( 5%)
══════════════════════════════════════════════════════
```

### Deep scan

- Путь к каждому приложению под именем
- Summary: `N bundles found · M analysed · K error(s)`
- Разрешение обёрток App Store / iOS-on-Mac (нет `Contents/` у внешней оболочки)

Смотрите секцию **Intel only** — эти приложения стоит обновить.

## Структура проекта

```
src/
├── main.rs           # CLI → scan → report
├── cli/              # парсинг аргументов
├── scan/             # shallow и deep
├── bundle/           # анализ .app
├── macho/            # парсер Mach-O / FAT
├── models/           # типы данных
├── report/           # вывод в терминал
└── utils/            # ANSI, сортировка
```

## Как это работает

1. Находит `.app` бандлы (shallow или рекурсивно).
2. Разрешает обёртки до внутреннего бандла (`WrappedBundle`, `Wrapper/`).
3. Ищет исполняемый файл через `Info.plist` → `CFBundleExecutable`.
4. Читает 4 KB заголовка Mach-O / FAT и определяет CPU type.
5. Группирует и печатает отчёт с progress bar.

Только чтение ФС — без сети и изменений системы.

## Ограничения

- Кастомные пути сканирования пока не поддерживаются.
- Не проверяет плагины и helper-утилиты внутри бандлов.
- **Open using Rosetta** не меняет классификацию universal-бинарника.
- Защищённые директории попадают в **Scan errors**.

## Тесты

```bash
cargo test
```

## Лицензия

MIT — см. [LICENSE](LICENSE).

## Contributing

Issues и PR приветствуются. Идеи:

- Флаг `--path` для своих директорий
- Экспорт JSON / CSV
