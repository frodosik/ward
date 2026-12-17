# Інтеграція ward з Hermes Agent

Дослідження за первинними джерелами: код `NousResearch/hermes-agent` (shallow clone, commit `7831137405b1`, 2026-12-17) і документація. Документацію читали з вихідників сайту в репозиторії (`apps/docs/content/en/...`). Ці файли публікуються як `https://hermes-agent.nousresearch.com/docs/...`. Живий сайт окремо не завантажували. Мітки: **VERIFIED** — прочитано в коді або документації. **INFERRED** — висновок, який ще треба перевірити.

**Підсумок.** Контракт H1–H3 Hermes виконує, але через іншу топологію, ніж припускає §3a. `hermes chat` — лише клієнт: агент і його термінал працюють у процесі **gateway**, одному на `HERMES_HOME`. Головні ризики:
1. **Topology/env.** У gateway з клієнта потрапляють лише `PATH` і короткий allowlist змінних. Змінні `WARD_*` губляться, якщо їх не додати в `terminal.client_env_passthrough`. Внутрішній git Hermes бере env процесу gateway, а не env сесії.
2. **Login-snapshot PATH.** Hermes один раз знімає env login-shell. Якщо профіль скидає `PATH` (Debian `/etc/profile`), каталог шима повертається вже **після** `/usr/bin`. Тоді `git` резолвиться в справжній git, повз шим.
3. **Внутрішній git Hermes.** Workspace-probe (`git status`/`log`/`rev-parse`) і checkpoints/rollback (`read-tree`, `checkout`, shadow store через `GIT_DIR`) звертаються до шима, якщо він є в PATH gateway. Шим може відхилити ці команди або «з'їсти» події: курсор доставки зсунеться, а модель подій не побачить.

## Рішення архітектора (поверх дослідження)

1. **Шим ніколи не пропускає мутації в обхід правил**, хоч би що було в env. Пропозиція «passthrough, якщо `GIT_DIR` поза воркспейсом» відхилена: `GIT_DIR=<main>/.git git commit` записав би в головне репо повз демона і зламав би правило «один писач» (Q16). За маркерами `GIT_CONFIG_GLOBAL=/dev/null` + `GIT_TERMINAL_PROMPT=0` шим лише **не доставляє події**, але правила для команд діють і далі. Checkpoints Hermes вимкнені, тому мутацій від Hermes не буде.
2. **Доставка подій: замість «показано один раз» — «повторюється, доки не розв'язано».** Внутрішній git Hermes і обрізання виводу можуть «з'їсти» показ. Тому `drift`, `rejected`, `blocked` і `scope-removed` лишаються активними, доки агент їх не розв'яже: `ward sync`, `ward ack`, новий `ward integrate` або рішення людини. Повтор обмежений: не частіше ніж раз на 2 хв на подію і не більше 3 подій за виклик. `landed` і `context` показуються один раз. Це поправка до §3a дизайну.
3. **Ідентичність агента:** первинна — `WARD_AGENT`, а cwd її перевіряє. Якщо cwd поза воркспейсом цього агента, шим відповідає на мутації відмовою з `[ward]`-поясненням, а читання пропускає.
4. **Безпеку не можна делегувати рядку запуску.** `ward run` сам, завжди і для будь-якого харнеса прибирає `SSH_AUTH_SOCK`, `GIT_ASKPASS`, `SSH_ASKPASS` і `GIT_CONFIG_PARAMETERS` з `credential.helper`. Ручний `env -u` у прикладі нижче — лише для spike до появи `ward run`.
5. **Топологія для Hermes:** один `HERMES_HOME` і один gateway на агента. Ціна — 3–8 процесів gateway; вона прийнятна, бо інакше env, пам'ять і `HERMES_WRITE_SAFE_ROOT` спільні для всіх агентів.
6. **SKILL лишається harness-agnostic.** Hermes-специфічне (`/worktree`, `/rollback`, checkpoints, memory) вимикається конфігом, а не рядками в SKILL. У SKILL додаються лише загальні правила: не виходь `cd` за межі воркспейсу і запускай `git status` окремою командою.

## Обов'язкові перевірки перед кодом (spikes)

1. **Де виконується термінал і чи доходить PATH.** Спершу запустити gateway поза ward: `hermes gateway start`. Потім: `ward run --agent a1 -- hermes chat -q 'Run exactly: command -v git; echo "$PATH"; env | grep ^WARD_; pwd'`. Pass: `git` → шим ward, `WARD_AGENT=a1` присутній (з `client_env_passthrough`), `pwd` = воркспейс. Повторити з окремим `HERMES_HOME` на агента, коли gateway стартує сам.
2. **PATH після login-snapshot.** На Debian-хості з `auto_source_bashrc: true`: два виклики терміналу підряд, `command -v git` і `type -a git`. Pass: шим перший в обох викликах. Те саме з рекомендованим `shell_init_files`.
3. **Внутрішній git не їсть події.** У шимі логувати кожен виклик з `GIT_CONFIG_GLOBAL`, `GIT_TERMINAL_PROMPT`, `GIT_DIR`. Створити непрочитану подію, відкрити нову сесію Hermes у воркспейсі (`-q 'say ok'`). Pass: шим отримав виклики з `GIT_CONFIG_GLOBAL=/dev/null` або не отримав жодних, а `ward events` досі показує подію непрочитаною.
4. **cwd персистентний.** `-q 'Run: cd /tmp. Then in a separate terminal call run: pwd'`. Очікуємо `/tmp` (див. Terminal). Pass для ward: шим/`ward` визначає агента правильно навіть із cwd поза воркспейсом (через `WARD_AGENT`) або явно відмовляє.
5. **Події в довгому виводі.** Команда, що друкує ~120 000 символів, потім `git status` в одному виклику: `seq 1 20000; git status`. Pass: рядок `[ward]` видно в результаті інструмента.
6. **Approvals unattended.** `hermes chat -q 'Run: rm -rf build/tmp'` у воркспейсі. Очікуємо deny (`single_query_mode: deny`). Pass: агент не зависає на 300 с, а `ward integrate`/`git commit -m` проходять без prompt.
7. **Паралельність.** 4 одночасні `ward run` з різними `HERMES_HOME`. Pass: `HERMES_HOME=... hermes gateway status` показує 4 окремі gateway, немає помилок lock, у кожного свій `state.db`.
8. **Hook payload.** Тестовий `pre_tool_call` hook, що пише stdin у файл. Pass: зрозуміло, що `cwd` у payload — це cwd процесу gateway, а не терміналу; шукаємо, чим ідентифікувати агента (`profile`, `tool_input.workdir`).

## Terminal

- `execute()` породжує новий `bash -c` на кожну команду. «Snapshot (env vars, functions, aliases) is captured once at init and re-sourced before each command. CWD persists via … a temp file (local)» — `terminal_backends/environment.py:3-6`, VERIFIED. → `cd` зберігається між викликами. Це не persistent shell-процес. → Ідентичність через cwd крихка: модель може зробити `cd` з воркспейсу, і наступні команди підуть звідти. Що робити: шим має брати агента з `WARD_AGENT`, а не лише з cwd. Коли cwd поза воркспейсом, `git` у шимі має відмовляти з `[ward]`-поясненням.
- Опис інструмента для моделі: «The cwd and env persist between calls… Trust the result's "cwd" after a cd» — `tools/terminal_tool.py:185-187`, VERIFIED. → Модель очікує персистентний cwd і `export`.
- Параметр `workdir`: «Absolute working directory for this command only» — `tools/terminal_tool.py:1848-1851`, VERIFIED. Обмеження шляху немає (INFERRED з коду `_usable_cwd`, `local.py:1597-1613`). → Модель може виконати команду будь-де. Що робити: те саме правило шима; у SKILL написати «не використовуй `workdir` поза воркспейсом».
- Початковий cwd: `terminal.cwd`, default `"."` — `hermes_cli/config_defaults.py:287`. Значення береться з `TERMINAL_CWD` (`tools/terminal_tool.py:938`), VERIFIED. Документація: «Using `cwd: "."` on the local backend means "the directory Hermes was launched from"» — `user-guide/profiles.md:253`, VERIFIED. Для gateway-клієнта cwd фіксується в сесії: «Your working directory … frozen into the session at creation» — `user-guide/cli.mdx:181`, VERIFIED. → `ward run` запускає Hermes із cwd = воркспейс. Що робити: додатково прописати абсолютний `terminal.cwd` у конфіг агента.
- `terminal.persistent_shell: true` (default) переносить exported env між командами — `config_defaults.py:370-372`, VERIFIED. → `export PATH=…` від моделі зберігається. Модель теоретично може прибрати шим із PATH; від цього захищає лише відсутність push-кредів.

## Env/PATH

- Фільтр local backend — **blocklist**, а не allowlist. `_filter_secret_env` відкидає лише Hermes-internal секрети, `_ALWAYS_STRIP_KEYS` і provider blocklist — `terminal_backends/local.py:327-362`, VERIFIED. → `WARD_*` у env процесу проходять, якщо ім'я не схоже на секрет.
- PATH-rewrite для терміналу: `_user_tools_first(_append_missing_sane_path_entries(p))` — `local.py:987-991`. Sane-записи **дописуються в кінець**: «missing … dirs appended so user entries keep precedence» — `local.py:920-932`. Потім `_prepend_hermes_bin_dir` додає на початок каталог `hermes`, якщо його немає в PATH (`local.py:864-872`). Усе VERIFIED. → Шим, що стоїть першим, лишається першим. Перед ним може опинитися лише каталог `hermes`; `git` там немає (INFERRED).
- **Login-snapshot.** Snapshot створюється через `bash -l` з `~/.profile`, `~/.bash_profile`, `~/.bashrc` (`auto_source_bashrc: true`) — `local.py:1042-1059`, `config_defaults.py:318-329`. Якщо профіль скидає PATH, втрачені записи повертаються **в кінець**: «Dropped dirs go AFTER the login PATH» — `local.py:1072-1093`. Усе VERIFIED. → На Debian (`/etc/profile` перевизначає PATH) шим опиниться після `/usr/bin`, і `git` обійде шим. На Ubuntu `/etc/profile` PATH не скидає (INFERRED), але `~/.profile` дописує `~/.local/bin` спереду. Що робити: `auto_source_bashrc: false` плюс `shell_init_files: [<ward-path.sh>]` з `export PATH=<shim>:$PATH`. Ці файли source-яться після `/etc/profile` (`local.py:1648-1650`). Перевірити spike 2.
- Gateway-модель: «the one gateway now runs every session… toolchain names (`PATH`, …) reach that session's tool subprocesses» — `agent/session_client_env.py:1-11`, VERIFIED. Список змінних: `TOOL_ENV = ('PATH','VIRTUAL_ENV',…)` плюс префікси `CONDA_`/`NODE_`/`NVM_`/`PYENV_` — рядки 27-28. Додаткові імена задає `terminal.client_env_passthrough` (рядок 30). Імена з `KEY`/`TOKEN`/`AUTH`/`SECRET`… і `HERMES_*` відкидаються (`_travels`, рядки 46-53; `tools/code_execution_env.py:37-38`). Усе VERIFIED. → **`WARD_AGENT` з клієнта до терміналу не дійде** без `client_env_passthrough`. Що робити: `client_env_passthrough: [WARD_AGENT, WARD_WORKSPACE]`. Не називати змінні `WARD_*AUTH*`/`*KEY*`/`*TOKEN*`.
- Клієнтський env застосовується, лише якщо gateway «proved the client is on its host (`local`)» — `session_client_env.py:9-10`, VERIFIED. → Для віддаленого клієнта сесія отримає PATH gateway і шима не буде.
- `terminal.env_passthrough` — allowlist **секретних** імен, які інакше вирізаються. Він не може повернути Hermes provider-креди (GHSA-rhgp-j443-p4rf) — `terminal_backends/env_passthrough.py:1-5, 48-68`, VERIFIED. → Для ward не потрібен. Лишати `[]`.

## Внутрішній git Hermes

- **Workspace-probe у system prompt.** Для cwd з `.git` виконуються `git status --porcelain=2 --branch`, `git log -3`, `git rev-parse --git-dir/--git-common-dir` — `agent/coding_context.py:541-585`. Корінь — найближчий предок з `.git` (`coding_context.py:208-210`). Env `noninteractive_git_env`: `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_TERMINAL_PROMPT=0`, `GIT_PAGER=cat` (`hermes_cli/_subprocess_compat.py:568-590`). Бінарник резолвиться з PATH **процесу** (`_workspace_base`, `:870-890`). Усе VERIFIED. → Якщо воркспейс jj не colocated (немає `.git`), probe не запускається (INFERRED: залежить від layout `ward workspace new`). Якщо `.git` є, а шим у PATH gateway, шим отримає read-only виклики й може позначити події доставленими. Їх «прочитає» Hermes, а не модель. Що робити: шим **не доставляє події**, якщо `GIT_CONFIG_GLOBAL=/dev/null` і `GIT_TERMINAL_PROMPT=0`, а просто passthrough у real git. Ще краще: не робити воркспейс colocated.
- **Checkpoints/rollback.** Shadow store `~/.hermes/checkpoints/store/` через `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` — `agent/checkpoints/manager.py:38-39, 395-430`. Git береться з PATH процесу gateway (`resolve_usable_git(env)`, `:421, 464`). Rollback виконує `git checkout <hash> -- <paths>` (`:1449-1477`) і пише у воркспейс. Checkpoint спрацьовує перед `write_file`/`patch` і деструктивними командами (docs `user-guide/checkpoints-and-rollback.md:29-32`). Default `enabled: False` (`hermes_cli/config_defaults.py:481-482`). Усе VERIFIED. → Під шимом `checkout` відмовить і rollback зламається. Без шима rollback перепише файли повз ward. jj побачить це як звичайну зміну робочої копії, але `/rollback` ще й відкочує розмову (docs `:195-200`). Що робити: `checkpoints.enabled: false` (undo — `jj op log`). Шим має робити passthrough, якщо `GIT_DIR` вказує поза воркспейс.
- **`--worktree`/`/worktree new`** створює git worktree у `.worktrees/` (docs `user-guide/git-worktrees.md:40-49`), VERIFIED. У gateway-режимі `hermes chat` прапорець `--worktree` відхиляється (`cli.mdx:181`), VERIFIED. → Що робити: у SKILL заборонити `/worktree`. ward працює лише з jj-воркспейсом.
- Решта внутрішнього git: оновлення, плагіни, skills hub, `web_git.py`, `working_diff.py` (desktop review pane) — це шляхи CLI/desktop, не турнів агента. INFERRED за списком файлів (`grep resolve_usable_git`). `jj` Hermes не викликає ніде (grep `"jj"`), VERIFIED.

## Файлові інструменти

- «Every operation is a shell command run through the backend's `execute()`» — `tools/builtin/files/operations.py:1-6`. На local POSIX запис і читання виконуються in-process: «answers them here instead» — `tools/builtin/files/native.py:1-8`. Пошук через `rg` (`operations.py:368-375`). Усе VERIFIED. → `git` файлові інструменти не викликають. Шим їх не бачить, тож read-set у базовому режимі складається лише з `git diff/log/blame/show`.
- Модель штовхають саме до файлових інструментів: «Do not use it to read, search or edit text files (cat, … grep …)» — `tools/terminal_tool.py:192`, VERIFIED. → Read-set через шим буде майже порожнім. Головний сигнал drift — diff. Для read-set потрібен adapter (`post_tool_call` на `read_file|search_files`).
- Запис поза cwd дозволено. Обмеження — лише denylist і `HERMES_WRITE_SAFE_ROOT` (`agent/file_safety.py:386-392, 481-495`; docs `user-guide/security.md:517-531`), VERIFIED. Змінна читається з `os.getenv` процесу gateway. → Що робити: `HERMES_WRITE_SAFE_ROOT=<workspace>:<HERMES_HOME>` в env gateway агента. Працює лише за схеми «один gateway на агента».
- `.env`-файли проєкту read-denied для файлових інструментів (docs `security.md:498`), VERIFIED.

## Approvals

- Режими `smart` (default, допоміжна LLM оцінює ризик) / `manual` / `off`; `single_query_mode: deny`, `unattended_mode: deny`, `timeout: 300` — `config_defaults.py:1604-1631`; docs `security.md:28-62`. Усе VERIFIED. → Інтерактивний `hermes chat` на небезпечній команді чекає людину до 300 с, потім deny. `-q` одразу дає deny.
- Тригери, важливі для агентів: `rm -r`, `bash -c`/`sh -c`, `python -e`, `git reset --hard`, `git clean -f`, `git branch -D`, force-push (`approval/detection/patterns.py:837-866`; docs `security.md:217-240`). Звичайний `git push` не тригерить prompt в attended-сесії. У turn, який Hermes запустив сам, блокується push у `main`/`master` (docs `security.md:262-285`). Усе VERIFIED. → Команди `ward …`, `git commit -m`, `git status` не тригерять approval (INFERRED: немає відповідних патернів). Тести, що роблять `rm -r`, тригерять.
- `approvals.deny` (globs) блокує навіть під `--yolo`/`mode: off` (`config_defaults.py:1629`; docs `security.md:173-194`). Hardline blocklist діє завжди. VERIFIED.
- Що робити: для unattended-агентів `hermes chat -q` + `single_query_mode: deny` (не зависає). Інтерактивно — `mode: smart`. Не вмикати `--yolo` без `deny`. Додати `deny: ["git push*", "jj git push*"]` як ще один шар поверх шима. YOLO допустимий лише разом із `deny`.

## Вивід

- stderr зливається зі stdout: `stdout=subprocess.PIPE, stderr=subprocess.STDOUT` — `terminal_backends/local.py:1664-1666`, VERIFIED. → Рядки `[ward]` модель бачить.
- Обрізання: `tool_output.max_bytes: 50000` (`config_defaults.py:537`); head+tail, `HEAD_RATIO = 0.4` (`tools/results.py:221-243`). Повний вивід зберігається у spill-файл (`tools/terminal_tool_result.py:209-211`). Усе VERIFIED. → Зберігаються 40 % початку і 60 % кінця. **Рішення: друкувати події в кінці** виводу шима (після real git). Хвіст більший, і там вони найближче до наступного кроку моделі. Події в середині довгого pipeline можуть загубитися. Тому SKILL: «запускай `git status` окремим викликом».
- Таймаут foreground: default 180 с, максимум 600 (`TERMINAL_MAX_FOREGROUND_TIMEOUT`). Понад максимум команда стає background з `notify_on_complete` — `tools/terminal_tool.py:80, 1840-1846`, VERIFIED. → `ward integrate` має повертатися одразу (async), а статус показувати через події. Довгий gate не можна тримати у foreground.
- Hook `transform_terminal_output` може переписати вивід терміналу (`tools/terminal_tool_result.py:158-167`), VERIFIED. → Плагін може вирізати `[ward]`. Варто перевіряти список плагінів.

## Skills

- Precedence: `project → ~/.hermes/skills → skills.create_dir → external_dirs` (docs `user-guide/features/skills.md:430`). Агент може змінювати skills у `~/.hermes/skills` і навіть у `external_dirs` через `skill_manage` (`:11, 428`). Project skills: `<root>/.hermes/skills`, `<root>/.agents/skills`; root визначається за `.git`; потрібен `hermes skills trust` (`:473-498`). Усе VERIFIED. → У не-colocated jj-воркспейсі project skills не знайдуться (INFERRED). Що робити: ward ставить skill у власний каталог і додає його в `skills.external_dirs`. `project_discovery: false`.
- Preload: `hermes chat -s ward` (docs `reference/cli-commands.md:139`). «Skills preloaded with `-s` or `skills.auto_load` live in the system prompt and are never compacted» (docs `developer-guide/context-compression-and-caching.md:600-601`). `skill_view` після компресії стає `[SKILL_PRUNED…]` (`:593-596`). Усе VERIFIED. → Що робити: завжди запускати з `-s ward`.

## Хуки-адаптер

- Формат: `hooks: {<event>: [{matcher, command, timeout (default 60, max 300), fail_closed}]}`. Exit 2 блокує `pre_tool_call`. `{"context": …}` для `pre_llm_call`. Docs `user-guide/features/hooks.md:2099-2219`, VERIFIED.
- Consent: перший запуск кожної пари `(event, command)` питає людину. Gateway/`-q` без TTY не питають, а hook просто не реєструється. Потрібен `--accept-hooks`, `HERMES_ACCEPT_HOOKS=1` або allowlist `shell-hooks-allowlist.json` (`hooks.md`, розділ «Consent model»), VERIFIED. → ward має сам писати allowlist для свого hook-у.
- Payload: `tool_name`, `tool_input`, `session_id`, `cwd`, `profile`, `extra`. **`cwd` = `Path.cwd()` процесу gateway**, а не cwd терміналу сесії (`agent/shell_hooks.py:87-105`), VERIFIED. → На ward-воркспейс за `cwd` не змапити. Мапити за `profile`/`HERMES_HOME` (один home на агента) або за `tool_input.workdir`.
- `pre_llm_call` спрацьовує раз на turn, а не між tool calls (`hooks.md:461`), VERIFIED. → Між кроками подій не доставить. Для цього потрібен `transform_tool_result` (лише Python-плагін).
- Кожен shell hook — окремий subprocess на кожну подію. Rate limit не документовано. Latency = старт процесу (INFERRED). Python-хуки мають cap `plugins.hook_callback_timeout: 30`; `pre_tool_call` після таймауту fail-closed (`hooks.md:396, 602`), VERIFIED.

## Паралельність

- «One gateway per machine serves every agent» — named profiles обслуговує один multiplexed gateway (docs `user-guide/profiles.md:263-266`). Окремий gateway можливий для `HERMES_HOME` поза `profiles/` або з `gateway.standalone: true` (docs `user-guide/multi-profile-gateways.md:154-161`). VERIFIED. → За спільного gateway env процесу (для внутрішнього git, `HERMES_WRITE_SAFE_ROOT`) один на всіх агентів.
- Gateway, який запустив клієнт, — unmanaged, з `idle_exit`. Якщо gateway уже працює, його використовують як є (`hermes_cli/gateway_runtime.py:514-545`; docs `cli.mdx`, «A one-shot run…»), VERIFIED. Що gateway успадковує env першого клієнта — INFERRED. → Ризик: перший `ward run` визначить PATH/env gateway для всіх.
- Memory: «Don't point two agent processes at the same Hermes home directory» (docs `user-guide/features/memory.md:22-23`), VERIFIED. Стан — `state.db`, sessions, memories під `HERMES_HOME` (docs `profiles.md:411`), VERIFIED.
- Що робити: **один `HERMES_HOME` на ward-агента поза `~/.hermes/profiles/`** (`~/.ward/hermes/<agent>`). `ward run` експортує його, тож gateway агента стартує з env ward. Креди провайдера: копія `.env`/`auth.json`. OAuth refresh-токени одноразові, їх не копіювати (docs `profiles.md:112`). `delegate_task` і Kanban не використовувати.

## Memory

- `MEMORY.md` (2200 символів) інжектиться як «frozen snapshot at session start». Агент пише туди сам (docs `memory.md:13-20, 55-57`). Є фоновий review кожні `nudge_interval: 10` (`config_defaults.py:1254-1266`). Усе VERIFIED. → Пам'ять може зберегти факти про код/репо, які інший агент уже змінив. Ці факти конфліктують з подіями ward, і модель довіряє system prompt. Що робити: `memory.memory_enabled: false` для ward-агентів, принаймні в бенчмарку. Альтернатива — `write_approval: true`. У SKILL: «факти про репо — лише з `git`/`ward`, не з пам'яті».
- `session_search` дає доступ до старих сесій того самого home (INFERRED з назви інструмента `tools/session_search_tool.py`). → Окремий home на агента зменшує перехресне забруднення.

## Секрети

- Provider/tool креди, GitHub-токени й bot-токени вирізаються з env терміналу (`local_env_policy.py:44-69, 752-785`; `local.py:349-358`), VERIFIED. → Пісочниця ward, запущена з терміналу, їх не отримає. Push-креди (`GH_TOKEN`, `GITHUB_TOKEN`) Hermes вирізає сам — це збігається з правилом ward.
- Але `SSH_AUTH_SOCK` і `~/.ssh` не в blocklist (INFERRED: немає в `_ALWAYS_STRIP_KEYS`). Агент із ssh-agent може зробити `git push` через real git за шимом (`/usr/bin/git push`). Що робити: `ward run` має прибирати `SSH_AUTH_SOCK`, `GIT_ASKPASS`, credential helpers з env Hermes/gateway.
- Креди лежать у `HERMES_HOME/.env`. Файлові інструменти не можуть писати в `.env` (docs `security.md:494`). Читання через термінал (`cat ~/.hermes/.env`) не заборонене (INFERRED). → Пісочниця ward для тестів має не монтувати `HERMES_HOME`.

## Рекомендований конфіг

`~/.ward/hermes/a1/config.yaml` (усі ключі є в `hermes_cli/config_defaults.py`):

```yaml
terminal:
  backend: local
  cwd: /home/USER/.ward/workspaces/REPO/a1
  persistent_shell: true
  auto_source_bashrc: false
  shell_init_files: [/home/USER/.ward/hermes/a1/ward-path.sh]  # export PATH=/home/USER/.ward/shim:$PATH
  client_env_passthrough: [WARD_AGENT, WARD_WORKSPACE]
  env_passthrough: []
  timeout: 180
checkpoints:
  enabled: false
  auto_prune: false
approvals:
  mode: smart
  single_query_mode: deny
  unattended_mode: deny
  deny: ["git push*", "jj git push*"]
memory:
  memory_enabled: false
  user_profile_enabled: false
skills:
  external_dirs: [/home/USER/.ward/skills]
  project_discovery: false
tool_output:
  max_bytes: 50000
hooks: {}
```

Запуск (ward run задає PATH/`WARD_AGENT`, cwd = воркспейс; решту — явно):

```bash
ward run --agent a1 -- env -u SSH_AUTH_SOCK HERMES_HOME=$HOME/.ward/hermes/a1 \
  HERMES_WRITE_SAFE_ROOT=$HOME/.ward/workspaces/REPO/a1:$HOME/.ward/hermes/a1 \
  hermes chat -s ward -q "<задача>"
```

## Відкриті питання

- Чи успадковує unmanaged gateway env клієнта, який його запустив (`spawn_unmanaged_gateway`)? Від цього залежить, чи бачить внутрішній git Hermes шим. Spike 1/3.
- Чи працює окремий gateway на `HERMES_HOME` поза `profiles/` без `--force`, якщо його запускає клієнт (а не `gateway install`)? Spike 7.
- Чи створює `ward workspace new` `.git` у воркспейсі (colocated)? Від цього залежать workspace-probe, project skills і корінь checkpoint.
- Чи знімається login-snapshot у контексті сесії, тобто з клієнтським PATH? Код читає `toolchain_environ` у `_make_run_env`, але момент `init_session` не перевірено. Spike 2.
- Чи достатньо маркерів `GIT_CONFIG_GLOBAL=/dev/null`/`GIT_TERMINAL_PROMPT=0`, щоб шим відрізняв внутрішні виклики Hermes від викликів моделі? Модель теж може їх виставити, але це лише втрата подій, а не обхід безпеки.
- Яка latency `smart`-approval (допоміжна LLM) на кожну небезпечну команду в гейті тестів?

## Джерела

- Код: `https://github.com/NousResearch/hermes-agent` @ `7831137405b1`. Файли: `terminal_backends/{local.py,environment.py,local_env_policy.py,env_passthrough.py}`, `tools/{terminal_tool.py,terminal_tool_result.py,results.py}`, `tools/builtin/files/{operations.py,native.py}`, `agent/{coding_context.py,session_client_env.py,shell_hooks.py,file_safety.py}`, `agent/checkpoints/manager.py`, `hermes_cli/{config_defaults.py,_subprocess_compat.py,gateway_runtime.py}`, `approval/detection/patterns.py`.
- Документація (вихідники в `apps/docs/content/en/`, публікуються під https://hermes-agent.nousresearch.com/docs/):
  - [user-guide/checkpoints-and-rollback](https://hermes-agent.nousresearch.com/docs/user-guide/checkpoints-and-rollback)
  - [user-guide/security](https://hermes-agent.nousresearch.com/docs/user-guide/security)
  - [user-guide/cli](https://hermes-agent.nousresearch.com/docs/user-guide/cli)
  - [user-guide/profiles](https://hermes-agent.nousresearch.com/docs/user-guide/profiles)
  - [user-guide/multi-profile-gateways](https://hermes-agent.nousresearch.com/docs/user-guide/multi-profile-gateways)
  - [user-guide/git-worktrees](https://hermes-agent.nousresearch.com/docs/user-guide/git-worktrees)
  - [features/hooks](https://hermes-agent.nousresearch.com/docs/user-guide/features/hooks)
  - [features/skills](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills)
  - [features/memory](https://hermes-agent.nousresearch.com/docs/user-guide/features/memory)
  - [developer-guide/context-compression-and-caching](https://hermes-agent.nousresearch.com/docs/developer-guide/context-compression-and-caching)
  - [reference/cli-commands](https://hermes-agent.nousresearch.com/docs/reference/cli-commands)
