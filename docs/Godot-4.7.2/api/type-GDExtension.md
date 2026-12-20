# GDExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GDExtension.xml)

Собственная библиотека для GDExtension.

Тип ресурса [GDExtension](type-GDExtension.md) представляет собой [общую библиотеку](https://en.wikipedia.org/wiki/Shared_library), которая может расширить функциональность движка. Синглтон [GDExtensionManager](type-GDExtensionManager.md) отвечает за загрузку, перезагрузку и выгрузку ресурсов [GDExtension](type-GDExtension.md).
**Примечание:** Сам GDExtension не является языком сценариев и не имеет отношения к ресурсам [GDScript](type-GDScript.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GDExtension overview](../manual/engine_details/engine_api/gdextension/what_is_gdextension.html)
- [GDExtension example in C++](../manual/tutorials/scripting/cpp/gdextension_cpp_example.html)

## Методы

<a id="entry-04d2297c71e06e"></a>

### `get_minimum_library_initialization_level() → int`

[gdextension.cpp, строка 841](../source/core/990645d1851b24.html#f36)

Модификаторы `const`

Перечисление результата `GDExtension.InitializationLevel`

Возвращает минимальный уровень, необходимый для правильной инициализации этого расширения (см. перечисление `InitializationLevel`).

<a id="entry-543bc72fe19af1"></a>

### `is_library_open() → bool`

[gdextension.cpp, строка 837](../source/core/990645d1851b24.html#f35)

Модификаторы `const`

Возвращает `true`, если библиотека этого расширения была открыта.

## Константы и перечисления

<a id="entry-0530cb1b215601"></a>

### `INITIALIZATION_LEVEL_CORE`

Значение `0` · Перечисление `InitializationLevel`

Библиотека инициализируется одновременно с основными функциями движка.

<a id="entry-5138e8ff7a71e4"></a>

### `INITIALIZATION_LEVEL_SERVERS`

Значение `1` · Перечисление `InitializationLevel`

Библиотека инициализируется одновременно с серверами движка (например, [RenderingServer](type-RenderingServer.md) или [PhysicsServer3D](type-PhysicsServer3D.md)).

<a id="entry-11ed9a2d0b59a5"></a>

### `INITIALIZATION_LEVEL_SCENE`

Значение `2` · Перечисление `InitializationLevel`

Библиотека инициализируется одновременно с классами движка, связанными со сценой.

<a id="entry-058de3379b11f4"></a>

### `INITIALIZATION_LEVEL_EDITOR`

Значение `3` · Перечисление `InitializationLevel`

Библиотека инициализируется одновременно с классами редактора движка. Происходит только при загрузке GDExtension в редакторе.

## Реализация в исходниках

- [core/extension/gdextension.compat.inc](../source/core/921ff5b1a52f58.html)
- [core/extension/gdextension.cpp](../source/core/990645d1851b24.html)
- [core/extension/gdextension.h](../source/core/8a0983561bd520.html)
