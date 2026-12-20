# EditorExportPlatform

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorExportPlatform.xml)

Определяет поддерживаемую платформу экспорта и внутренне обеспечивает функциональность экспорта на эту платформу.

Базовый ресурс, который обеспечивает функциональность экспорта сборки выпуска проекта на платформу из редактора. Сохраняет метаданные, специфичные для платформы, такие как имя и поддерживаемые функции платформы, и выполняет экспорт проектов, файлов PCK и файлов ZIP. Использует шаблон экспорта для платформы, предоставленный во время экспорта проекта.
Используется в скриптах [EditorExportPlugin](type-EditorExportPlugin.md) для настройки платформенно-специфической настройки сцен и ресурсов. Подробнее см. `EditorExportPlugin._begin_customize_scenes` и `EditorExportPlugin._begin_customize_resources`.

editor · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-58c7f877eee58e"></a>

### `add_message(type: int, category: String, message: String) → void`

[editor_export_platform.h, строка 256](../source/editor/e4d82d41d5dec2.html#f9)

Аргумент `type` · Перечисление `EditorExportPlatform.ExportMessageType`

Добавляет сообщение в журнал экспорта, которое будет отображено после завершения экспорта.

<a id="entry-b2f8b2b55dfff9"></a>

### `clear_messages() → void`

[editor_export_platform.h, строка 255](../source/editor/e4d82d41d5dec2.html#f8)

Очищает журнал экспорта.

<a id="entry-9f3fa47e6ad684"></a>

### `create_preset() → EditorExportPreset`

[editor_export_platform.cpp, строка 616](../source/editor/a64507e1723f45.html#f17)

Создайте новый пресет для этой платформы.

<a id="entry-44abe8dc03bd9c"></a>

### `export_pack(preset: EditorExportPreset, debug: bool, path: String, flags: int = 0) → int`

[editor_export_platform.cpp, строка 2464](../source/editor/a64507e1723f45.html#f58)

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает архив PCK по адресу `path` для указанного `preset`.

<a id="entry-99e4513d765129"></a>

### `export_pack_patch(preset: EditorExportPreset, debug: bool, path: String, patches: PackedStringArray = PackedStringArray(), flags: int = 0) → int`

[editor_export_platform.cpp, строка 2474](../source/editor/a64507e1723f45.html#f60)

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает архив патча PCK в `path` для указанного `preset`, содержащий только файлы, которые были изменены с момента последнего патча.
**Примечание:** `patches` — это необязательное переопределение набора патчей, определенных в экспортном пресете. Если пусто, вместо него будут использоваться патчи, определенные в экспортном пресете.

<a id="entry-bcca7afb37ea58"></a>

### `export_project(preset: EditorExportPreset, debug: bool, path: String, flags: int = 0, notify: bool = true) → int`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает полноценный проект по адресу `path` для указанного `preset`. Если `notify` имеет значение `true`, плагины, использующие `EditorExportPlugin._export_begin`, будут вызываться в процессе.

<a id="entry-39ee4f64e595f0"></a>

### `export_project_files(preset: EditorExportPreset, debug: bool, save_cb: Callable, shared_cb: Callable = Callable()) → int`

[editor_export_platform.cpp, строка 1319](../source/editor/a64507e1723f45.html#f39)

Перечисление результата `Error`

Экспортирует файлы проекта для указанного пресета. Этот метод можно использовать для реализации пользовательского формата экспорта, отличного от PCK и ZIP. Один из обратных вызовов вызывается для каждого экспортированного файла.
`save_cb` вызывается для всех экспортированных файлов и имеет следующие аргументы: `file_path: String`, `file_data: PackedByteArray`, `file_index: int`, `file_count: int`, `encryption_include_filters: PackedStringArray`, `encryption_exclude_filters: PackedStringArray`, `encryption_key: PackedByteArray`.
`shared_cb` вызывается для экспортированных собственных общих/статических библиотек и имеет следующие аргументы: `file_path: String`, `tags: PackedStringArray`, `target_folder: String`.
**Примечание:** `file_index` и `file_count` предназначены только для отслеживания прогресса и не обязательно являются уникальными и точными.

<a id="entry-6f13c8ea3630ce"></a>

### `export_zip(preset: EditorExportPreset, debug: bool, path: String, flags: int = 0) → int`

[editor_export_platform.cpp, строка 2469](../source/editor/a64507e1723f45.html#f59)

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создать ZIP-архив по адресу `path` для указанного `preset`.

<a id="entry-5e2549aa10634f"></a>

### `export_zip_patch(preset: EditorExportPreset, debug: bool, path: String, patches: PackedStringArray = PackedStringArray(), flags: int = 0) → int`

[editor_export_platform.cpp, строка 2485](../source/editor/a64507e1723f45.html#f61)

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создайте архив ZIP патча в `path` для указанного `preset`, содержащий только файлы, которые были изменены с момента последнего патча.
**Примечание:** `patches` — это необязательное переопределение набора патчей, определенных в экспортном пресете. Если пусто, вместо него будут использоваться патчи, определенные в экспортном пресете.

<a id="entry-d898b4d73ab943"></a>

### `find_export_template(template_file_name: String) → Dictionary`

[editor_export_platform.cpp, строка 597](../source/editor/a64507e1723f45.html#f15)

Модификаторы `const`

Находит шаблон экспорта для платформы и возвращает [Dictionary](type-Dictionary.md) со следующими ключами: `path: String` и `error: String`. Этот метод предоставляется для удобства, и пользовательские платформы экспорта не обязаны его использовать или хранить шаблоны экспорта так же, как официальные шаблоны.

<a id="entry-13c643ee042ecb"></a>

### `gen_export_flags(flags: int) → PackedStringArray`

[editor_export_platform.cpp, строка 2496](../source/editor/a64507e1723f45.html#f62)

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Генерирует массив аргументов командной строки для шаблонов экспорта по умолчанию для флагов отладки и настроек редактора.

<a id="entry-ebfaaa03a3a88a"></a>

### `get_current_presets() → Array`

[editor_export_platform.cpp, строка 2727](../source/editor/a64507e1723f45.html#f67)

Модификаторы `const`

Возвращает массив [EditorExportPreset](type-EditorExportPreset.md) для этой платформы.

<a id="entry-d8ae4d99e80edf"></a>

### `get_forced_export_files(preset: EditorExportPreset = null) → PackedStringArray`

[editor_export_platform.cpp, строка 1246](../source/editor/a64507e1723f45.html#f35)

Модификаторы `static`

Возвращает массив имен основных файлов, которые всегда следует экспортировать независимо от предустановленной конфигурации.

<a id="entry-23149c2facd6dc"></a>

### `get_internal_export_files(preset: EditorExportPreset, debug: bool) → Dictionary`

[editor_export_platform.cpp, строка 1180](../source/editor/a64507e1723f45.html#f34)

Возвращает дополнительные файлы, которые всегда должны экспортироваться независимо от предустановленной конфигурации и не являются частью исходного кода проекта. Возвращаемый [Dictionary](type-Dictionary.md) содержит ключи имени файла ([String](type-String.md)) и соответствующие им необработанные данные ([PackedByteArray](type-PackedByteArray.md)).

<a id="entry-2a68773a719fbd"></a>

### `get_message_category(index: int) → String`

Модификаторы `const`

Возвращает категорию сообщения для сообщения с заданным `index`.

<a id="entry-d55cf23a3ac533"></a>

### `get_message_count() → int`

[editor_export_platform.h, строка 277](../source/editor/e4d82d41d5dec2.html#f10)

Модификаторы `const`

Возвращает количество сообщений в журнале экспорта.

<a id="entry-ab99d2faea89a9"></a>

### `get_message_text(index: int) → String`

Модификаторы `const`

Возвращает текст сообщения с заданным `index`.

<a id="entry-7598d9cfa0394f"></a>

### `get_message_type(index: int) → int`

Модификаторы `const`

Перечисление результата `EditorExportPlatform.ExportMessageType`

Возвращает тип сообщения с заданным `index`.

<a id="entry-0cad18babb500d"></a>

### `get_os_name() → String`

Модификаторы `const`

Возвращает имя экспортируемой операционной системы, обрабатываемой этим классом [EditorExportPlatform](type-EditorExportPlatform.md), как понятную строку. Возможные возвращаемые значения: `Windows`, `Linux`, `macOS`, `Android`, `iOS`, и `Web`.

<a id="entry-32fb2a2e0b8553"></a>

### `get_worst_message_type() → int`

[editor_export_platform.h, строка 301](../source/editor/e4d82d41d5dec2.html#f15)

Модификаторы `const`

Перечисление результата `EditorExportPlatform.ExportMessageType`

Возвращает наиболее серьезный тип сообщения, присутствующий в данный момент в журнале экспорта.

<a id="entry-034882af95bb26"></a>

### `save_pack(preset: EditorExportPreset, debug: bool, path: String, embed: bool = false) → Dictionary`

[editor_export_platform.cpp, строка 2289](../source/editor/a64507e1723f45.html#f54)

Сохраняет архив PCK и возвращает [Dictionary](type-Dictionary.md) со следующими ключами: `result: Error`, `so_files: Array` (массив общих/статических объектов, содержащий словари со следующими ключами: `path: String`, `tags: PackedStringArray` и `target_folder: String`). 
Если `embed` равен `true`, содержимое PCK добавляется в конец файла `path` и возвращаемый [Dictionary](type-Dictionary.md) дополнительно включает следующие ключи: `embedded_start: int` (смещение внедренного PCK) и `embedded_size: int` (размер внедренного PCK).

<a id="entry-77970fae9cd041"></a>

### `save_pack_patch(preset: EditorExportPreset, debug: bool, path: String) → Dictionary`

[editor_export_platform.cpp, строка 2411](../source/editor/a64507e1723f45.html#f55)

Сохраняет архив исправлений PCK и возвращает [Dictionary](type-Dictionary.md) со следующими ключами: `result: Error`, `so_files: Array` (массив общих/статических объектов, содержащий словари со следующими ключами: `path: String`, `tags: PackedStringArray` и `target_folder: String`).

<a id="entry-0095a43acbfd66"></a>

### `save_zip(preset: EditorExportPreset, debug: bool, path: String) → Dictionary`

[editor_export_platform.cpp, строка 2415](../source/editor/a64507e1723f45.html#f56)

Сохраняет ZIP-архив и возвращает [Dictionary](type-Dictionary.md) со следующими ключами: `result: Error`, `so_files: Array` (массив общих/статических объектов, содержащий словари со следующими ключами: `path: String`, `tags: PackedStringArray` и `target_folder: String`).

<a id="entry-aeefd3e5c48dd5"></a>

### `save_zip_patch(preset: EditorExportPreset, debug: bool, path: String) → Dictionary`

[editor_export_platform.cpp, строка 2460](../source/editor/a64507e1723f45.html#f57)

Сохраняет архив ZIP с исправлениями и возвращает [Dictionary](type-Dictionary.md) со следующими ключами: `result: Error`, `so_files: Array` (массив общих/статических объектов, содержащий словари со следующими ключами: `path: String`, `tags: PackedStringArray` и `target_folder: String`).

<a id="entry-b306edfd20499c"></a>

### `ssh_push_to_remote(host: String, port: String, scp_args: PackedStringArray, src_file: String, dst_file: String) → int`

[editor_export_platform.cpp, строка 2682](../source/editor/a64507e1723f45.html#f66)

Модификаторы `const`

Перечисление результата `Error`

Загружает указанный файл по протоколу SCP на удаленный хост.

<a id="entry-4b9fd5a200cd42"></a>

### `ssh_run_on_remote(host: String, port: String, ssh_arg: PackedStringArray, cmd_args: String, output: Array = [], port_fwd: int = -1) → int`

[editor_export_platform.cpp, строка 2588](../source/editor/a64507e1723f45.html#f64)

Модификаторы `const`

Перечисление результата `Error`

Выполняет указанную команду на удаленном хосте по протоколу SSH и возвращает вывод команды в `output`.

<a id="entry-fc4d0890ff3e9d"></a>

### `ssh_run_on_remote_no_wait(host: String, port: String, ssh_args: PackedStringArray, cmd_args: String, port_fwd: int = -1) → int`

[editor_export_platform.cpp, строка 2645](../source/editor/a64507e1723f45.html#f65)

Модификаторы `const`

Выполняет указанную команду на удаленном хосте по протоколу SSH и возвращает идентификатор процесса (на удаленном хосте), не дожидаясь завершения команды.

## Константы и перечисления

<a id="entry-63f3ea9fd76429"></a>

### `EXPORT_MESSAGE_NONE`

Значение `0` · Перечисление `ExportMessageType`

Неверный тип сообщения, используемый в качестве значения по умолчанию, если тип не указан.

<a id="entry-63360ac499496c"></a>

### `EXPORT_MESSAGE_INFO`

Значение `1` · Перечисление `ExportMessageType`

Тип сообщения для информационных сообщений, не влияющих на экспорт.

<a id="entry-cd4774d6c2f600"></a>

### `EXPORT_MESSAGE_WARNING`

Значение `2` · Перечисление `ExportMessageType`

Тип сообщения для предупреждающих сообщений, на которые следует обратить внимание, но которые все равно позволят завершить экспорт.

<a id="entry-6a8432095c21fd"></a>

### `EXPORT_MESSAGE_ERROR`

Значение `3` · Перечисление `ExportMessageType`

Тип сообщения для сообщений об ошибках, которые необходимо устранить и которые приводят к сбою экспорта.

<a id="entry-c9f8870e8f2cf2"></a>

### `DEBUG_FLAG_DUMB_CLIENT`

Значение `1` · Перечисление `DebugFlags` · Битовая маска `true`

Флаг устанавливается, если отлаживаемый удалённо проект должен использовать удалённую файловую систему. Если он установлен, `gen_export_flags` добавит аргументы командной строки `--remote-fs` и `--remote-fs-password` (если определён `EditorSettings.filesystem/file_server/password`) к возвращаемому списку.

<a id="entry-e9bc75a0e58977"></a>

### `DEBUG_FLAG_REMOTE_DEBUG`

Значение `2` · Перечисление `DebugFlags` · Битовая маска `true`

Флаг устанавливается, если включена удалённая отладка. Если он установлен, `gen_export_flags` добавит аргументы командной строки `--remote-debug` и `--breakpoints` (если точки останова выбраны в редакторе скриптов или добавлены плагином) к возвращаемому списку.

<a id="entry-18550a098d8e38"></a>

### `DEBUG_FLAG_REMOTE_DEBUG_LOCALHOST`

Значение `4` · Перечисление `DebugFlags` · Битовая маска `true`

Флаг устанавливается, если удаленно отлаживаемый проект запущен на локальном хосте. Если установлено, `gen_export_flags` будет использовать `localhost` вместо `EditorSettings.network/debug/remote_host` в качестве удаленного хоста отладчика.

<a id="entry-10d0beab05f30c"></a>

### `DEBUG_FLAG_VIEW_COLLISIONS`

Значение `8` · Перечисление `DebugFlags` · Битовая маска `true`

Флаг устанавливается, если включена опция удалённой отладки «Видимые формы столкновений». Если этот флаг установлен, `gen_export_flags` добавит аргумент командной строки `--debug-collisions` к возвращаемому списку.

<a id="entry-8c759f6a7a1528"></a>

### `DEBUG_FLAG_VIEW_NAVIGATION`

Значение `16` · Перечисление `DebugFlags` · Битовая маска `true`

Флаг устанавливается, если включена опция удалённой отладки «Видимая навигация». Если она установлена, `gen_export_flags` добавит аргумент командной строки `--debug-navigation` к возвращаемому списку.

## Реализация в исходниках

- [editor/export/editor_export_platform.compat.inc](../source/editor/0ed95064a557f8.html)
- [editor/export/editor_export_platform.cpp](../source/editor/a64507e1723f45.html)
- [editor/export/editor_export_platform.h](../source/editor/e4d82d41d5dec2.html)
