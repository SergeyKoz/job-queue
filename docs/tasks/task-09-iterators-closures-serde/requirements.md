# Домашнє завдання 9. Замикання, ітератори, serde та конфігурація

**Опис:** додати до курсового проєкту типізований конфіг `AppConfig` зі змінних середовища і JSON-вивід для звіту імпорту та статистики черги. Робота продовжує практику, на якій з'явилися `QueueStats`, `DeadLetter` і команда `stats`.

## Матеріали

- [Презентація 9](slides.pdf), слайди 18–22 і 24–32
- Навчальний файл [jobs_import_practice.csv](../../../jobs_import_practice.csv)

## Що зробити

- [ ] Описати `AppConfig` з трьома полями:

  | Поле | Змінна | Допустимі значення | За замовчуванням |
  |---|---|---|---|
  | `workers: usize` | `JOBQ_WORKERS` | `1..=64` | 4 |
  | `max_attempts: u8` | `JOBQ_MAX_ATTEMPTS` | `1..=10` | 3 |
  | `output: OutputFormat` | `JOBQ_OUTPUT` | `text` або `json` | `text` |

  Якщо змінну не задано, діє значення за замовчуванням. Описати ці значення у README.
- [ ] Описати `OutputFormat` — enum `Text | Json` з `impl FromStr`.
- [ ] Описати `ConfigError` через `thiserror` з двома варіантами:
  - `Invalid` — значення не розбирається;
  - `OutOfRange` — значення поза діапазоном.

  Текст помилки містить назву змінної і отримане значення.
- [ ] Конфіг читається один раз при старті в `main.rs` і передається далі як звичайна структура:
  - бізнес-логіка не викликає `env::var`;
  - конфіг живе в шарі `infrastructure`;
  - команда `create` бере кількість спроб з `AppConfig`.
- [ ] Некоректний конфіг зупиняє програму до виконання команди: повідомлення в stderr, код виходу 1.
- [ ] Додати JSON-вивід для звіту імпорту. `ImportReport::summary()` будує DTO `ImportSummary` з полями `total`, `valid`, `invalid`, `by_kind` і `errors`. Кожна помилка в `errors` — `{ line, error }`.
- [ ] Доменні типи, `TaskRow` і `LineError` лишаються без serde.
- [ ] З `JOBQ_OUTPUT=json` команди `preview` і `stats` друкують JSON, з `text` — звичний текстовий вивід. Ключі в JSON мають стабільний порядок, тому використовується `BTreeMap`.
- [ ] Покрити тестами розбір конфігу, не змінюючи середовище процесу, тобто без `set_var`. Наприклад, розбір можна винести у функцію, що приймає джерело значень (замикання `|key| -> Option<String>` або `HashMap`), а `from_env` лише передає їй `std::env::var`.

## Як перевірити

| Сценарій | Очікуваний результат |
|---|---|
| Без змінних `JOBQ_*` | 4 воркери, 3 спроби, текстовий вивід |
| `JOBQ_WORKERS=0` | `invalid configuration`, причина: `JOBQ_WORKERS=0 is out of range 1..=64`, код виходу 1 |
| `JOBQ_WORKERS=many` | Причина: `JOBQ_WORKERS="many" is not a valid number`, код виходу 1 |
| `JOBQ_OUTPUT=xml` | Повідомлення з назвою змінної і значенням `xml`, код виходу 1 |
| `JOBQ_OUTPUT=json preview jobs_import_practice.csv` | `total` 100, `valid` 90, `invalid` 10. В `errors` рядки 11, 23, 34, 45, 57, 68, 78, 91, 96, 101. `by_kind` як у [ДЗ 2](../task-02-import-preview/requirements.md#як-перевірити) |
| `JOBQ_OUTPUT=json stats jobs_import_practice.csv` | `total` 90, `finished` 90. `by_status`: `dead_lettered` 9, `succeeded` 81. `average_attempts` 109 / 90 ≈ 1,21. У `dead_letters` 9 задач `report_generation` |

## Критерії оцінювання

- [ ] некоректне значення зупиняє програму з назвою змінної в повідомленні;
- [ ] значення за замовчуванням описані;
- [ ] бізнес-логіка не читає `env::var`;
- [ ] JSON звіту імпорту містить номери рядків і тексти помилок;
- [ ] тести конфігу не викликають `set_var`;
- [ ] CI зелений.
