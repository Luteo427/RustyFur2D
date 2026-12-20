# EditorVCSInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorVCSInterface.xml)

Интерфейс системы контроля версий (VCS), который считывает и записывает данные в используемую локальную систему VCS.

Определяет API, который редактор использует для извлечения информации из базовой VCS. Реализация этого API включена в плагины VCS, которые являются плагинами GDExtension, которые наследуют [EditorVCSInterface](type-EditorVCSInterface.md) и присоединяются (по требованию) к единичному экземпляру [EditorVCSInterface](type-EditorVCSInterface.md). Вместо того, чтобы выполнять задачу самостоятельно, все виртуальные функции, перечисленные ниже, вызывают внутренне переопределенные функции в плагинах VCS для обеспечения работы по принципу plug-n-play. Пользовательский плагин VCS должен наследовать от [EditorVCSInterface](type-EditorVCSInterface.md) и переопределять каждую из этих виртуальных функций.

editor · Создание экземпляра через ClassDB доступно

## Руководства

- [Version control systems](../manual/tutorials/best_practices/version_control_systems.html)

## Методы

<a id="entry-331397048690be"></a>

### `_allow_amends() → bool`

Модификаторы `virtual`

Возвращает значение, указывающее, разрешает ли плагин внесение изменений в коммит.

<a id="entry-8dffa3f4c7e8b6"></a>

### `_checkout_branch(branch_name: String) → bool`

Модификаторы `virtual required`

Извлекает `branch_name` в VCS.

<a id="entry-005c68c976067c"></a>

### `_commit(msg: String, amend: bool) → void`

Модификаторы `virtual`

Фиксирует текущие изменения в индексе и применяет коммит `msg` к результирующему коммиту. Если `amend` имеет значение `true`, коммит изменит самый последний коммит.

<a id="entry-48d14c0374ebcc"></a>

### `_create_branch(branch_name: String) → void`

Модификаторы `virtual required`

Создает новую ветку с именем `branch_name` в VCS.

<a id="entry-ca6e6ab2df9655"></a>

### `_create_remote(remote_name: String, remote_url: String) → void`

Модификаторы `virtual required`

Создает новый удаленный пункт назначения с именем `remote_name` и указывает на `remote_url`. Это может быть удаленный HTTPS или удаленный SSH.

<a id="entry-07f45317469e2e"></a>

### `_discard_file(file_path: String) → void`

Модификаторы `virtual required`

Отменяет изменения, внесенные в файл, расположенный по адресу `file_path`.

<a id="entry-b5ef02002dd451"></a>

### `_fetch(remote: String) → void`

Модификаторы `virtual required`

Извлекает новые изменения из `remote`, но не записывает изменения в текущий рабочий каталог. Эквивалентно `git fetch`.

<a id="entry-e80ebdf3e6e0fe"></a>

### `_get_branch_list() → String[]`

Модификаторы `virtual required`

Получает экземпляр [Array](type-Array.md) из [String](type-String.md), содержащих доступные имена ветвей в VCS.

<a id="entry-833296c8a50568"></a>

### `_get_current_branch_name() → String`

Модификаторы `virtual required`

Получает текущее имя ветви, определенное в VCS.

<a id="entry-6d5a6c96638908"></a>

### `_get_diff(identifier: String, area: int) → Dictionary[]`

Модификаторы `virtual required`

Возвращает массив элементов [Dictionary](type-Dictionary.md) (см. `create_diff_file`, `create_diff_hunk`, `create_diff_line`, `add_line_diffs_into_diff_hunk` и `add_diff_hunks_into_diff_file`), каждый из которых содержит информацию о diff. Если `identifier` является путем к файлу, возвращает diff файла, а если это идентификатор фиксации, то возвращает diff фиксации.

<a id="entry-8817f61e640e3e"></a>

### `_get_line_diff(file_path: String, text: String) → Dictionary[]`

Модификаторы `virtual required`

Возвращает [Array](type-Array.md) элементов [Dictionary](type-Dictionary.md) (см. `create_diff_hunk`), каждый из которых содержит разницу строк между файлом по адресу `file_path` и переданным `text`.

<a id="entry-3f0bd0a10ee665"></a>

### `_get_modified_files_data() → Dictionary[]`

Модификаторы `virtual required`

Возвращает [Array](type-Array.md) элементов [Dictionary](type-Dictionary.md) (см. `create_status_file`), каждый из которых содержит данные о состоянии каждого измененного файла в папке проекта.

<a id="entry-0d4b07307eeabf"></a>

### `_get_previous_commits(max_commits: int) → Dictionary[]`

Модификаторы `virtual required`

Возвращает [Array](type-Array.md) элементов [Dictionary](type-Dictionary.md) (см. `create_commit`), каждый из которых содержит данные о прошлой фиксации.

<a id="entry-b7b838d8e93ad7"></a>

### `_get_remotes() → String[]`

Модификаторы `virtual required`

Возвращает [Array](type-Array.md) из [String](type-String.md), каждая из которых содержит имя удаленного устройства, настроенного в VCS.

<a id="entry-2c2ce40089d1ae"></a>

### `_get_vcs_name() → String`

Модификаторы `virtual required`

Возвращает имя базового поставщика VCS.

<a id="entry-0726d200574277"></a>

### `_initialize(project_path: String) → bool`

Модификаторы `virtual required`

Инициализирует плагин VCS при вызове из редактора. Возвращает, был ли успешно инициализирован плагин. Проект VCS инициализируется в `project_path`.

<a id="entry-986b35903f3308"></a>

### `_pull(remote: String) → void`

Модификаторы `virtual required`

Извлекает изменения из удаленного. Это может привести к конфликтам слияния.

<a id="entry-97dc7cb880e4ed"></a>

### `_push(remote: String, force: bool) → void`

Модификаторы `virtual required`

Отправляет изменения на `remote`. Если `force` равно `true`, принудительная отправка переопределит историю изменений, уже имеющуюся на удаленном.

<a id="entry-b7c43236818c31"></a>

### `_remove_branch(branch_name: String) → void`

Модификаторы `virtual required`

Удалить ветку из локальной VCS.

<a id="entry-a8fa48006c047e"></a>

### `_remove_remote(remote_name: String) → void`

Модификаторы `virtual required`

Удалить удаленный объект из локальной VCS.

<a id="entry-5b60c3c6712fad"></a>

### `_set_credentials(username: String, password: String, ssh_public_key_path: String, ssh_private_key_path: String, ssh_passphrase: String) → void`

Модификаторы `virtual required`

Установите учетные данные пользователя в базовой системе контроля версий. `username` и `password` используются только во время аутентификации HTTPS, если иное не указано в удаленном URL. `ssh_public_key_path`, `ssh_private_key_path` и `ssh_passphrase` используются только во время аутентификации SSH.

<a id="entry-cbbb53c02583ff"></a>

### `_shut_down() → bool`

Модификаторы `virtual required`

Выключает экземпляр плагина VCS. Вызывается, когда пользователь либо закрывает редактор, либо выключает плагин VCS через пользовательский интерфейс редактора.

<a id="entry-2b1187343ed374"></a>

### `_stage_file(file_path: String) → void`

Модификаторы `virtual required`

Помещает файл, находящийся по адресу `file_path`, в подготовленную область.

<a id="entry-80dc057063c383"></a>

### `_unstage_file(file_path: String) → void`

Модификаторы `virtual required`

Перемещает файл, находящийся по адресу `file_path`, из подготовленной области в неподготовленную область.

<a id="entry-2b7447d38d102a"></a>

### `add_diff_hunks_into_diff_file(diff_file: Dictionary, diff_hunks: Dictionary[]) → Dictionary`

[editor_vcs_interface.cpp, строка 258](../source/editor/32ca7d7440bd45.html#f30)

Вспомогательная функция для добавления массива `diff_hunks` в `diff_file`.

<a id="entry-59da2e7847f6db"></a>

### `add_line_diffs_into_diff_hunk(diff_hunk: Dictionary, line_diffs: Dictionary[]) → Dictionary`

[editor_vcs_interface.cpp, строка 235](../source/editor/32ca7d7440bd45.html#f27)

Вспомогательная функция для добавления массива `line_diffs` в `diff_hunk`.

<a id="entry-ee132b4e60e346"></a>

### `create_commit(msg: String, author: String, id: String, unix_timestamp: int, offset_minutes: int) → Dictionary`

[editor_vcs_interface.cpp, строка 248](../source/editor/32ca7d7440bd45.html#f29)

Вспомогательная функция для создания элемента коммита [Dictionary](type-Dictionary.md). `msg` — сообщение коммита. `author` — отдельная удобочитаемая строка, содержащая все данные автора, например, адрес электронной почты и имя, настроенные в VCS. `id` — идентификатор коммита в любом формате, который ваша VCS может предоставить идентификатору коммитов. `unix_timestamp` — временная метка UTC Unix, указывающая на время создания коммита. `offset_minutes` — смещение часового пояса в минутах, записанное относительно системного часового пояса, в котором был создан коммит.

<a id="entry-3fbeaca67e49e4"></a>

### `create_diff_file(new_file: String, old_file: String) → Dictionary`

[editor_vcs_interface.cpp, строка 240](../source/editor/32ca7d7440bd45.html#f28)

Вспомогательная функция для создания [Dictionary](type-Dictionary.md) для хранения старых и новых путей к файлам различий.

<a id="entry-bd750cd49b97bf"></a>

### `create_diff_hunk(old_start: int, new_start: int, old_lines: int, new_lines: int) → Dictionary`

[editor_vcs_interface.cpp, строка 225](../source/editor/32ca7d7440bd45.html#f26)

Вспомогательная функция для создания [Dictionary](type-Dictionary.md) для хранения данных diff hunk. `old_start` — начальный номер строки в старом файле. `new_start` — начальный номер строки в новом файле. `old_lines` — количество строк в старом файле. `new_lines` — количество строк в новом файле.

<a id="entry-6d066e999fc5d4"></a>

### `create_diff_line(new_line_no: int, old_line_no: int, content: String, status: String) → Dictionary`

[editor_vcs_interface.cpp, строка 215](../source/editor/32ca7d7440bd45.html#f25)

Вспомогательная функция для создания [Dictionary](type-Dictionary.md) для хранения разницы строк. `new_line_no` — номер строки в новом файле (может быть `-1`, если строка удалена). `old_line_no` — номер строки в старом файле (может быть `-1`, если строка добавлена). `content` — текст разницы. `status` — строка из одного символа, в которой хранится начало строки.

<a id="entry-395ee6953686cb"></a>

### `create_status_file(file_path: String, change_type: int, area: int) → Dictionary`

[editor_vcs_interface.cpp, строка 263](../source/editor/32ca7d7440bd45.html#f31)

Аргумент `change_type` · Перечисление `EditorVCSInterface.ChangeType`

Аргумент `area` · Перечисление `EditorVCSInterface.TreeArea`

Вспомогательная функция для создания [Dictionary](type-Dictionary.md), используемого редактором для чтения статуса файла.

<a id="entry-2831fc96498919"></a>

### `popup_error(msg: String) → void`

[editor_vcs_interface.cpp, строка 38](../source/editor/32ca7d7440bd45.html#f0)

Выводит сообщение об ошибке в редакторе, которое отображается как исходящее от базовой VCS. Используйте это, чтобы показать сообщения об ошибках, специфичные для VCS.

## Константы и перечисления

<a id="entry-13aab593f8932f"></a>

### `CHANGE_TYPE_NEW`

Значение `0` · Перечисление `ChangeType`

Добавлен новый файл.

<a id="entry-64644bb6e6ea54"></a>

### `CHANGE_TYPE_MODIFIED`

Значение `1` · Перечисление `ChangeType`

Ранее добавленный файл был изменен.

<a id="entry-290ae792befda6"></a>

### `CHANGE_TYPE_RENAMED`

Значение `2` · Перечисление `ChangeType`

Ранее добавленный файл был переименован.

<a id="entry-da944257906668"></a>

### `CHANGE_TYPE_DELETED`

Значение `3` · Перечисление `ChangeType`

Ранее добавленный файл был удален.

<a id="entry-809feb19067e0d"></a>

### `CHANGE_TYPE_TYPECHANGE`

Значение `4` · Перечисление `ChangeType`

Ранее добавленный файл был изменен типом.

<a id="entry-7666189c006f58"></a>

### `CHANGE_TYPE_UNMERGED`

Значение `5` · Перечисление `ChangeType`

Файл остается необъединенным.

<a id="entry-71d702b8311ad4"></a>

### `TREE_AREA_COMMIT`

Значение `0` · Перечисление `TreeArea`

В области коммита обнаружен коммит.

<a id="entry-287fae83bcefc1"></a>

### `TREE_AREA_STAGED`

Значение `1` · Перечисление `TreeArea`

Файл обнаружен в подготовленной области.

<a id="entry-3ade4889ce1828"></a>

### `TREE_AREA_UNSTAGED`

Значение `2` · Перечисление `TreeArea`

Обнаружен файл из неподготовленной области.

## Реализация в исходниках

- [editor/version_control/editor_vcs_interface.cpp](../source/editor/32ca7d7440bd45.html)
