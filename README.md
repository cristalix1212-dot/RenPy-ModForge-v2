# RenPy ModForge

**Репозиторий:** https://github.com/cristalix1212-dot/RenPy-ModForge-v2

Визуальный конструктор Ren'Py-новелл на Rust + egui. Без Electron, без браузера, без Ren'Py SDK для редактирования.

## Возможности

- Четыре панели: ассеты, сценарий, инспектор, холст 16:9.
- Импорт фонов, спрайтов, аудио и шрифтов через системные диалоги.
- Персонажи с цветом реплик и привязкой спрайтов.
- Шаги: фон, спрайт, реплика, выбор, переменная, условие, случайность,
  скример, музыка, **стоп-музыка на выбранном слайде**, произвольный код Ren'Py.
- Вложенные ветки условий и случайностей, перемещение шагов.
- Встроенный плеер: печать текста, выборы, условия, случайность, звук,
  сохранения в слоты, откат назад.
- Настройка главного меню, окна диалогов и quick menu прямо на холсте.
- Четыре темы, импорт/экспорт темы в JSON.
- Сохранение проекта в `.modforge` вместе с sidecar-ассетами.
- Экспорт готового Ren'Py-проекта в ZIP.
- **Импорт существующего Ren'Py-проекта** (папка с `game/`): персонажи,
  изображения, аудио, шрифт, основные операторы `label start`, меню, условия,
  случайность, музыка, стоп-музыка и оформление экранов.
- Встроенный обучающий режим (кнопка «🎓 Обучение» или `F1`).

## Тестовая новелла

В `examples/` лежит готовая новелла **«Маяк»**:

- `examples/test_novel.modforge` — проект;
- `examples/test_novel_assets/` — sidecar-ассеты.

Каждый тип шага используется в ней минимум дважды. Автотесты проверяют:
- загрузку проекта и sidecar;
- прохождение новеллы до конца в плеере;
- экспорт в Ren'Py, повторный импорт и сохранение UI;
- прохождение `lint` в Ren'Py 8.3.4.

Откройте приложение → «Открыть» → `examples/test_novel.modforge` → «▶ Играть».

## Короткая философская новелла

**«Комната невыбранных дверей»** — готовая игра на ~10 минут:

- `examples/philosophical_novel.modforge` — проект;
- `examples/philosophical_novel_assets/` — фоны, спрайты, музыка и шрифт;
- `examples/philosophical_novel_README.md` — инструкция и описание.

Откройте приложение → «Открыть» → `examples/philosophical_novel.modforge` → «▶ Играть».

## Как собрать `.exe` на Windows

Готового `.exe` в репозитории нет специально:

- он больше лимита GitHub в 100 МБ;
- `.gitignore` исключает `*.exe` и `target/`;
- собранный файл — артефакт, а не исходник.

Сборка проверена на Windows 10/11 x64. Нужны **Rust 1.76+** и C/C++-тулчейн для
нативных зависимостей (`ring`, `cpal`/`rodio`).

### 1. Установить Rust

Скачай и запусти [rustup-init.exe](https://rustup.rs/), либо:

```powershell
winget install Rustlang.Rustup
```

После установки открой **новый** терминал и проверь:

```powershell
rustc --version
cargo --version
```

### 2. Установить C/C++-тулчейн

Вариант A — MSVC (рекомендуется rustup по умолчанию):

1. Установи [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
2. Отметь workload **«Разработка классических приложений на C++»**.
3. Убедись, что активен MSVC-тулчейн:

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

Вариант B — MinGW-w64 (именно так собирался этот релиз):

1. Установи MinGW-w64, например через [MSYS2](https://www.msys2.org/).
2. Добавь папку с `gcc.exe` в `PATH`.
3. Активируй GNU-тулчейн Rust:

```powershell
rustup default stable-x86_64-pc-windows-gnu
```

Проверка:

```powershell
gcc --version
```

### 3. Скачать и собрать

```powershell
git clone https://github.com/cristalix1212-dot/RenPy-ModForge-v2.git
cd RenPy-ModForge-v2
cargo build --release
```

Первая сборка скачивает зависимости и может занять 10–30 минут.

Готовый файл:

```text
target\release\renpy-modforge.exe
```

### 4. Скопировать в удобное место

```powershell
Copy-Item .\target\release\renpy-modforge.exe .\RenPy-ModForge-v2.exe
```

Или одной командой через готовый скрипт:

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Скрипт соберёт release, скопирует `.exe` в корень проекта и выведет SHA-256.

### Отладочная сборка

```powershell
cargo build
```

Файл будет в `target\debug\renpy-modforge.exe`. Он больше и медленнее release,
но собирается быстрее.

### Проверки

```powershell
cargo check --all-targets
cargo test --all-targets
```

Ren'Py SDK для сборки и запуска **не нужен**. SDK нужен только для проверки
сгенерированного `.rpy` через `renpy.exe <project> lint`.

### Если нужен готовый файл без сборки

Скачивай его из раздела **Releases**:

`https://github.com/cristalix1212-dot/RenPy-ModForge-v2/releases`

## Импорт Ren'Py

1. Нажмите «↻ Ren'Py» в верхней панели.
2. Выберите папку проекта (внутри должна быть `game/` с `.rpy`).
3. Приложение разберёт `script.rpy`, `options.rpy`, `gui.rpy`, `screens.rpy`.

Поддерживаются операторы, которые генерирует ModForge, и типовые Ren'Py-конструкции.
Неизвестные строки внутри `label start` сохраняются как шаг «Код Ren'Py», чтобы
ничего не потерять. Сложные `init python`, `screen`-язык и произвольные ATL
переносятся не полностью — для них используйте шаг «Код Ren'Py» после импорта.

## Ограничения

- Полный Ren'Py SDK не входит в репозиторий.
- Импорт не исполняет Python-код проекта и не переносит произвольные экраны.
- Для распространения модов соблюдайте лицензии исходных ассетов и Ren'Py.

## Лицензия

Код — MIT, см. [LICENSE](LICENSE). Демонстрационные ассеты созданы для этого
проекта; шрифт DejaVu распространяется по лицензии DejaVu Fonts License.
