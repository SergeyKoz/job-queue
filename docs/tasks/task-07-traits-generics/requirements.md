# Домашнє завдання 7. Дженерики і трейти

**Опис:** додати сервіс створення, отримання й скасування задач. Сервіс працює через трейт `JobRepository` і не знає, яке сховище під ним. Бізнес-логіку покрити юніт-тестами без реальної бази даних. Робота продовжує практику, на якій з'явилися трейт `JobRepository`, `InMemoryJobRepository` поверх `HashMap`, а також функції `import_jobs` і `run_pending`.

## Матеріали

- [Презентація 7](slides.pdf), слайди 9–11 і 24–31
- Навчальний файл [jobs_import_practice.csv](../../../jobs_import_practice.csv)

## Що зробити

- [ ] Описати `JobService<R: JobRepository>` з методами:
  - `create(new: NewJob) -> Result<JobId, AppError>`;
  - `get(id: JobId) -> Result<Job, AppError>`;
  - `cancel(id: JobId) -> Result<Job, AppError>`.

  Сервіс залежить лише від трейту і не згадує `HashMap`. Трейт лежить у шарі `application`, реалізація — в `infrastructure`. Конкретне сховище обирає `main.rs`.
- [ ] Розрізнити дві ситуації:
  - задача відсутня — `AppError::NotFound(JobId)`;
  - сховище не відповіло — `RepoError` доходить до викликача оператором `?` через `#[from]`.
- [ ] Додати до `RepoError` варіант `Unavailable(String)` для недоступного сховища.
- [ ] `cancel` завантажує задачу, викликає доменний метод `cancel()` і зберігає результат через `update`. Якщо доменний метод повернув `TransitionError`, у сховищі нічого не змінюється.
- [ ] Написати тестовий дублікат `BrokenRepository`, який реалізує `JobRepository` і з кожного методу повертає `RepoError::Unavailable`.
- [ ] Покрити сервіс тестами на `InMemoryJobRepository` і `BrokenRepository`. Тест контракту `check_contract` з практики має проходити й далі.

## Як перевірити

| Сценарій | Очікуваний результат |
|---|---|
| `create`, потім `get` з отриманим id | Задача в стані `Pending`, в історії подія `Created` |
| `get` з id, якого немає у сховищі | `AppError::NotFound` з цим id |
| `cancel` задачі в стані `Pending` | Задача в стані `Cancelled`, `get` повертає її вже скасованою |
| `cancel` задачі в стані `Succeeded` | `TransitionError`, стан та історія задачі у сховищі без змін |
| `create` або `get` через `BrokenRepository` | Помилка `RepoError::Unavailable` всередині `AppError` |
| `run jobs_import_practice.csv` | Підсумок як у ДЗ 5: 81 / 9 / 109. Першими виконуються задачі з вищим пріоритетом |
| `cargo test` | Проходить без бази даних, файлів і мережі |

## Критерії оцінювання

- [ ] сервіс залежить від трейту `JobRepository` і не згадує `HashMap`;
- [ ] відсутня задача дає `NotFound`;
- [ ] помилка сховища доходить до викликача через `?`;
- [ ] тести не потребують бази даних;
- [ ] CI зелений.
