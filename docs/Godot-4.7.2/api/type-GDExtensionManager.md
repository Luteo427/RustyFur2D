# GDExtensionManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GDExtensionManager.xml)

Предоставляет доступ к функционалу GDExtension.

GDExtensionManager загружает, инициализирует и отслеживает все доступные библиотеки [GDExtension](type-GDExtension.md) в проекте.
**Примечание:** Не беспокойтесь о GDExtension, если вы не знаете, что делаете.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [GDExtension overview](../manual/engine_details/engine_api/gdextension/what_is_gdextension.html)
- [GDExtension example in C++](../manual/tutorials/scripting/cpp/gdextension_cpp_example.html)

## Методы

<a id="entry-e2922120c54f62"></a>

### `get_extension(path: String) → GDExtension`

[gdextension_manager.cpp, строка 244](../source/core/dc18e6ed2e71c1.html#f10)

Возвращает [GDExtension](type-GDExtension.md) для указанного файла `path` или `null`, если он не был загружен или не существует.

<a id="entry-049158f91fc911"></a>

### `get_loaded_extensions() → PackedStringArray`

[gdextension_manager.cpp, строка 237](../source/core/dc18e6ed2e71c1.html#f9)

Модификаторы `const`

Возвращает пути к файлам всех загруженных в данный момент расширений.

<a id="entry-6646cdb84539b5"></a>

### `is_extension_loaded(path: String) → bool`

[gdextension_manager.cpp, строка 233](../source/core/dc18e6ed2e71c1.html#f8)

Модификаторы `const`

Возвращает `true`, если расширение в указанном файле `path` уже было успешно загружено. См. также `get_loaded_extensions`.

<a id="entry-be524b888e6d07"></a>

### `load_extension(path: String) → int`

[gdextension_manager.cpp, строка 115](../source/core/dc18e6ed2e71c1.html#f3)

Перечисление результата `GDExtensionManager.LoadStatus`

Загружает расширение по абсолютному пути к файлу. [Param path] должен указывать на допустимый [GDExtension](type-GDExtension.md). Возвращает `LOAD_STATUS_OK` в случае успеха.

<a id="entry-2058ea0c67f3e1"></a>

### `load_extension_from_function(path: String, init_func: const GDExtensionInitializationFunction*) → int`

[gdextension_manager.cpp, строка 125](../source/core/dc18e6ed2e71c1.html#f4)

Перечисление результата `GDExtensionManager.LoadStatus`

Загружает расширение, уже находящееся в адресном пространстве, по указанному пути и с помощью функции инициализации. Параметр `path` должен быть уникальным и начинаться с `"libgodot://"`. В случае успеха возвращает `LOAD_STATUS_OK`.

<a id="entry-6c9f53320a7c14"></a>

### `reload_extension(path: String) → int`

[gdextension_manager.cpp, строка 158](../source/core/dc18e6ed2e71c1.html#f6)

Перечисление результата `GDExtensionManager.LoadStatus`

Перезагружает расширение по указанному пути к файлу. [Param path] должен указывать на допустимый [GDExtension](type-GDExtension.md), в противном случае этот метод может вернуть либо `LOAD_STATUS_NOT_LOADED`, либо `LOAD_STATUS_FAILED`.
**Примечание:** Вы можете перезагрузить расширения только в редакторе. В релизных сборках этот метод всегда терпит неудачу и возвращает `LOAD_STATUS_FAILED`.

<a id="entry-0d448d4b532394"></a>

### `unload_extension(path: String) → int`

[gdextension_manager.cpp, строка 213](../source/core/dc18e6ed2e71c1.html#f7)

Перечисление результата `GDExtensionManager.LoadStatus`

Выгружает расширение по пути к файлу. [Param path] должен указывать на уже загруженный [GDExtension](type-GDExtension.md), в противном случае этот метод возвращает `LOAD_STATUS_NOT_LOADED`.

## Сигналы

<a id="entry-60e0b1d5d71eee"></a>

### `extension_loaded(extension: GDExtension)`

Выдается после того, как редактор завершил загрузку нового расширения.
**Примечание:** Этот сигнал выдается только в сборках редактора.

<a id="entry-e648d02aeecd4b"></a>

### `extension_unloading(extension: GDExtension)`

Выдается до того, как редактор начинает выгружать расширение.
**Примечание:** Этот сигнал выдается только в сборках редактора.

<a id="entry-51d82d3bf8d270"></a>

### `extensions_reloaded()`

Генерируется после того, как редактор завершил перезагрузку одного или нескольких расширений.

## Константы и перечисления

<a id="entry-cf5fc7b41a9e78"></a>

### `LOAD_STATUS_OK`

Значение `0` · Перечисление `LoadStatus`

Расширение успешно загружено.

<a id="entry-6b147e89e9d6de"></a>

### `LOAD_STATUS_FAILED`

Значение `1` · Перечисление `LoadStatus`

Расширение не удалось загрузить, возможно, потому что оно не существует или у него отсутствуют зависимости.

<a id="entry-84bdc9a1c0a115"></a>

### `LOAD_STATUS_ALREADY_LOADED`

Значение `2` · Перечисление `LoadStatus`

Расширение уже загружено.

<a id="entry-f6a79aa3fe97e4"></a>

### `LOAD_STATUS_NOT_LOADED`

Значение `3` · Перечисление `LoadStatus`

Расширение не загружено.

<a id="entry-90a63f5fd9bf60"></a>

### `LOAD_STATUS_NEEDS_RESTART`

Значение `4` · Перечисление `LoadStatus`

Для полной загрузки расширения требуется перезапуск приложения.

## Реализация в исходниках

- [core/extension/gdextension_manager.cpp](../source/core/dc18e6ed2e71c1.html)
