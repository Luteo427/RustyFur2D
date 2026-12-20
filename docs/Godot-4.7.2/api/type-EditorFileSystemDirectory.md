# EditorFileSystemDirectory

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorFileSystemDirectory.xml)

Каталог для файловой системы ресурсов.

Более обобщенная, низкоуровневая вариация концепции каталога.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-d97c29dabc717f"></a>

### `find_dir_index(name: String) → int`

[editor_file_system.cpp, строка 72](../source/editor/671933287109ca.html#f1)

Модификаторы `const`

Возвращает индекс каталога с именем `name` или `-1`, если он не найден.

<a id="entry-d4c57cd5130f88"></a>

### `find_file_index(name: String) → int`

[editor_file_system.cpp, строка 63](../source/editor/671933287109ca.html#f0)

Модификаторы `const`

Возвращает индекс файла с именем `name` или `-1`, если файл не найден.

<a id="entry-5678a18855e56d"></a>

### `get_file(idx: int) → String`

[editor_file_system.cpp, строка 100](../source/editor/671933287109ca.html#f6)

Модификаторы `const`

Возвращает имя файла по индексу `idx`.

<a id="entry-2486ccb1afe1b0"></a>

### `get_file_count() → int`

[editor_file_system.cpp, строка 96](../source/editor/671933287109ca.html#f5)

Модификаторы `const`

Возвращает количество файлов в этом каталоге.

<a id="entry-fe069e0070c164"></a>

### `get_file_import_is_valid(idx: int) → bool`

[editor_file_system.cpp, строка 167](../source/editor/671933287109ca.html#f11)

Модификаторы `const`

Возвращает `true`, если файл с индексом `idx` импортирован правильно.

<a id="entry-49eebfac6fffd6"></a>

### `get_file_path(idx: int) → String`

[editor_file_system.cpp, строка 134](../source/editor/671933287109ca.html#f8)

Модификаторы `const`

Возвращает путь к файлу по индексу `idx`.

<a id="entry-ed5c41ff4684c4"></a>

### `get_file_script_class_extends(idx: int) → String`

[editor_file_system.cpp, строка 186](../source/editor/671933287109ca.html#f15)

Модификаторы `const`

Возвращает базовый класс класса скрипта, определенного в файле по индексу `idx`. Если файл не определяет класс скрипта с использованием синтаксиса `class_name`, будет возвращена пустая строка.

<a id="entry-e5e3019401a4ae"></a>

### `get_file_script_class_name(idx: int) → String`

[editor_file_system.cpp, строка 182](../source/editor/671933287109ca.html#f14)

Модификаторы `const`

Возвращает имя класса скрипта, определенного в файле по индексу `idx`. Если файл не определяет класс скрипта с использованием синтаксиса `class_name`, будет возвращена пустая строка.

<a id="entry-3d82ade7799eaf"></a>

### `get_file_type(idx: int) → StringName`

[editor_file_system.cpp, строка 198](../source/editor/671933287109ca.html#f18)

Модификаторы `const`

Возвращает тип ресурса файла по индексу `idx`. Это возвращает строку, например `"Resource"` или `"GDScript"`, *не* расширение файла, например `".gd"`.

<a id="entry-9efaa408af96c8"></a>

### `get_name() → String`

[editor_file_system.cpp, строка 208](../source/editor/671933287109ca.html#f20)

Возвращает имя этого каталога.

<a id="entry-da54a4e53d14ec"></a>

### `get_parent() → EditorFileSystemDirectory`

[editor_file_system.cpp, строка 212](../source/editor/671933287109ca.html#f21)

Возвращает родительский каталог для данного каталога или `null`, если вызывается для каталога по адресу `res://` или `user://`.

<a id="entry-90c7e91e0e1e2a"></a>

### `get_path() → String`

[editor_file_system.cpp, строка 106](../source/editor/671933287109ca.html#f7)

Модификаторы `const`

Возвращает путь к данному каталогу.

<a id="entry-61394e70e0269a"></a>

### `get_subdir(idx: int) → EditorFileSystemDirectory`

[editor_file_system.cpp, строка 91](../source/editor/671933287109ca.html#f4)

Возвращает подкаталог по индексу `idx`.

<a id="entry-865a18461b37b9"></a>

### `get_subdir_count() → int`

[editor_file_system.cpp, строка 87](../source/editor/671933287109ca.html#f3)

Модификаторы `const`

Возвращает количество подкаталогов в этом каталоге.

## Реализация в исходниках

- [editor/file_system/editor_file_system.cpp](../source/editor/671933287109ca.html)
