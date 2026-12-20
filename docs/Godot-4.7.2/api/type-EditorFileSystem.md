# EditorFileSystem

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorFileSystem.xml)

Файловая система ресурсов, как ее видит редактор.

Этот объект содержит информацию обо всех ресурсах в файловой системе, их типах и т. д.
**Примечание:** Этот класс не следует создавать напрямую. Вместо этого обращайтесь к синглтону с помощью `EditorInterface.get_resource_filesystem`.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-14b21855e24a82"></a>

### `get_file_type(path: String) → String`

[editor_file_system.cpp, строка 1983](../source/editor/671933287109ca.html#f58)

Модификаторы `const`

Возвращает тип ресурса файла, учитывая полный путь. Это возвращает строку, например `"Resource"` или `"GDScript"`, *не* расширение файла, например `".gd"`.

<a id="entry-509bba88fc609e"></a>

### `get_filesystem() → EditorFileSystemDirectory`

[editor_file_system.cpp, строка 1846](../source/editor/671933287109ca.html#f55)

Получает объект корневого каталога.

<a id="entry-c0f0b9aafa124e"></a>

### `get_filesystem_path(path: String) → EditorFileSystemDirectory`

[editor_file_system.cpp, строка 2022](../source/editor/671933287109ca.html#f61)

Возвращает представление файловой системы по адресу `path`.

<a id="entry-fbe5240a064c28"></a>

### `get_scanning_progress() → float`

[editor_file_system.cpp, строка 1842](../source/editor/671933287109ca.html#f54)

Модификаторы `const`

Возвращает ход сканирования от 0 до 1, если ФС сканируется.

<a id="entry-0974e8cbb7c40b"></a>

### `is_importing() → bool`

[editor_file_system.h, строка 385](../source/editor/90ac675b58f5a2.html#f11)

Модификаторы `const`

Возвращает `true`, если в данный момент происходит импорт ресурсов.

<a id="entry-0ddf4cba0c3517"></a>

### `is_scanning() → bool`

[editor_file_system.cpp, строка 1838](../source/editor/671933287109ca.html#f53)

Модификаторы `const`

Возвращает `true`, если файловая система сканируется.

<a id="entry-ce0c17e93da31c"></a>

### `reimport_files(files: PackedStringArray) → void`

[editor_file_system.cpp, строка 3258](../source/editor/671933287109ca.html#f92)

Повторно импортирует набор файлов. Вызывайте это, если эти файлы или их файлы `.import` были напрямую отредактированы скриптом или внешней программой.
Если тип файла изменился или файл был создан заново, используйте `update_file` или `scan`.
**Примечание:** Эта функция блокируется до завершения импорта. Однако итерация основного цикла, включая таймеры и `Node._process`, будет происходить во время процесса импорта из-за обновлений индикатора выполнения. Избегайте вызовов `reimport_files` или `scan` во время выполнения импорта.

<a id="entry-d2ef9f72e199ae"></a>

### `scan() → void`

[editor_file_system.cpp, строка 1084](../source/editor/671933287109ca.html#f40)

Сканировать файловую систему на предмет изменений.

<a id="entry-7c81b479db5eef"></a>

### `scan_sources() → void`

Проверяет, не изменился ли источник импортируемого ресурса.

<a id="entry-b129a9df643319"></a>

### `update_file(path: String) → void`

[editor_file_system.cpp, строка 2395](../source/editor/671933287109ca.html#f76)

Добавьте файл в существующий каталог или запланируйте обновление информации о файле при перезапуске редактора. Может использоваться для обновления текстовых файлов, сохраненных внешней программой. Это не импортирует файл. 
Для повторного импорта вызовите методы `reimport_files` или `scan`.

## Сигналы

<a id="entry-e32189eb8a498a"></a>

### `filesystem_changed()`

[editor_file_system.cpp, строка 2605](../source/editor/671933287109ca.html#f82)

Выдается при изменении файловой системы.

<a id="entry-430474c8ee4028"></a>

### `resources_reimported(resources: PackedStringArray)`

Вызывается при повторном импорте ресурса.

<a id="entry-9054d9250e4a5a"></a>

### `resources_reimporting(resources: PackedStringArray)`

Выдается перед повторным импортом ресурса.

<a id="entry-510990eda0022b"></a>

### `resources_reload(resources: PackedStringArray)`

Генерируется, если хотя бы один ресурс перезагружается при сканировании файловой системы.

<a id="entry-aed258065ba626"></a>

### `script_classes_updated()`

Генерируется при обновлении списка глобальных классов скриптов.

<a id="entry-e9ac8917e9ea95"></a>

### `sources_changed(exist: bool)`

Выдается, если изменился источник импортируемого файла.

## Реализация в исходниках

- [editor/file_system/editor_file_system.cpp](../source/editor/671933287109ca.html)
- [editor/file_system/editor_file_system.h](../source/editor/90ac675b58f5a2.html)
