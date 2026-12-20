# EditorFileSystemImportFormatSupportQuery

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorFileSystemImportFormatSupportQuery.xml)

Используется для запроса и настройки поддержки формата импорта.

Этот класс используется для запроса и настройки определенного формата импорта. Он используется совместно с плагинами импорта формата активов.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-3d88bc7c63c7fa"></a>

### `_get_file_extensions() → PackedStringArray`

Модификаторы `virtual required const`

Возвращает поддерживаемые расширения файлов.

<a id="entry-05e75a63cbec12"></a>

### `_is_active() → bool`

Модификаторы `virtual required const`

Возвращает, активен ли данный импортер.

<a id="entry-dfd5d2a5e4ad64"></a>

### `_query() → bool`

Модификаторы `virtual required const`

Поддержка запросов. Верните `false`, если импорт не должен продолжаться.

## Реализация в исходниках

- [editor/file_system/editor_file_system.cpp](../source/editor/671933287109ca.html)
- [editor/file_system/editor_file_system.h](../source/editor/90ac675b58f5a2.html)
