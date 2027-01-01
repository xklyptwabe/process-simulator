# Process Simulator

[![Останній випуск][release-badge]][latest] [![Windows CI][ci-badge]][ci] [![Ліцензія MIT][mit-badge]][mit] [![Windows x64][windows-badge]][latest]

Process Simulator — портативний застосунок для Windows, що запускає процеси-заглушки
під іменами виконуваних файлів ігор. Самі ігри не запускаються.

**[Завантажити останню версію для Windows][latest]** · [English](README.md)

**Process Simulator v0.1.0** · [Відкрити відео окремо](https://github.com/user-attachments/assets/c625dca0-03f7-458d-a79e-ce59788db665) (15 секунд, без звуку)

https://github.com/user-attachments/assets/c625dca0-03f7-458d-a79e-ce59788db665

## Завантаження та перевірка

Відкрийте розділ **Assets** на сторінці [останнього випуску][latest].
Збережіть `process-simulator.exe` і `sha256.txt` з одного випуску в одну папку.
Відкрийте в ній PowerShell і порівняйте контрольні суми SHA-256.

```powershell
(Get-FileHash .\process-simulator.exe -Algorithm SHA256).Hash -eq (Get-Content .\sha256.txt)
```

Якщо бачите `True`, відкрийте `process-simulator.exe`. Встановлення не потрібне.
Якщо бачите `False` або повідомлення про помилку, не запускайте застосунок
і завантажте обидва файли ще раз.

**Версія v0.1.0 не має цифрового підпису.** Контрольна сума дає змогу перевірити
цілісність файлу. Для перевірки особи видавця потрібен довірений цифровий підпис.

## Як почати сеанс

1. У полі **Пошук ігор** знайдіть гру в каталозі за назвою або псевдонімом.
   Спробуйте ввести `Celeste`.
2. Виберіть гру в результатах пошуку, щоб активувати кнопку **Почати**.
   Якщо доступно кілька виконуваних файлів, виберіть один зі списку.
3. Натисніть **Почати**. У розділі **Активні сеанси** кожен сеанс має свій таймер.
4. Натисніть **Зупинити** поруч із потрібним сеансом. Інші сеанси триватимуть.
   Коли ви закриєте застосунок, усі сеанси завершаться.

## Як це працює

Кожен сеанс запускає заглушку — невеликий процес Windows з іменем вибраного
виконуваного файлу. Почніть сеанс для Celeste, і на вкладці **Подробиці**
в Диспетчері завдань з’явиться `celeste.exe`, навіть якщо гру не встановлено.
Заглушка запускається зі згорнутим вікном і чекає на повідомлення Windows.

У меню **Налаштування → Папка заглушок** виберіть, де зберігати файли нових
сеансів. У меню **Налаштування → Мова** можна перемикатися між українською
та англійською.

Вбудований каталог доступний без інтернету вже під час першого запуску.
Якщо збережених даних немає або вони застаріли, під час запуску застосунок
пробує оновити каталог у фоновому режимі. Навіть якщо оновити дані не вдасться,
пошук у локальному каталозі працюватиме.

## Збірка у Windows

Установіть Visual Studio Build Tools із набором **Desktop development with C++**,
інструментами MSVC для x64/x86 і Windows SDK. За допомогою [rustup](https://rustup.rs/)
установіть стабільну версію Rust (`x86_64-pc-windows-msvc`).
У корені репозиторію виконайте в PowerShell такі команди.

```powershell
cargo test --workspace --locked
cargo build --release --locked -p process-simulator
```

Під час збірки заглушка й копія каталогу з репозиторію вбудовуються у файл
`target\release\process-simulator.exe`.

## Допомога та ліцензія

- У [посібнику для учасників](CONTRIBUTING.md) описано, як повідомити про помилку, запропонувати функцію або внести зміни.
- [Повідомте про вразливість приватно](https://github.com/xklyptwabe/process-simulator/security/advisories/new) на GitHub. Докладніше в [політиці безпеки](SECURITY.md).
- [Ліцензія MIT][mit]

[latest]: https://github.com/xklyptwabe/process-simulator/releases/latest
[ci]: https://github.com/xklyptwabe/process-simulator/actions/workflows/ci.yml
[mit]: LICENSE
[release-badge]: https://img.shields.io/github/v/release/xklyptwabe/process-simulator
[ci-badge]: https://img.shields.io/github/actions/workflow/status/xklyptwabe/process-simulator/ci.yml?branch=main&label=Windows%20CI
[mit-badge]: https://img.shields.io/badge/licence-MIT-blue
[windows-badge]: https://img.shields.io/badge/Windows-x64-0078D4
