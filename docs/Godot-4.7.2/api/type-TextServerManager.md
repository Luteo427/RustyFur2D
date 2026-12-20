# TextServerManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextServerManager.xml)

Синглтон для управления реализациями [TextServer](type-TextServer.md).

[TextServerManager](type-TextServerManager.md) — это API-бэкэнд для загрузки, перечисления и переключения [TextServer](type-TextServer.md).
**Примечание:** Переключение текстового сервера во время выполнения возможно, но сделает недействительными все шрифты и текстовые буферы. Перед этим обязательно выгрузите все элементы управления, шрифты и темы.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-44ca5a87c49b11"></a>

### `add_interface(interface: TextServer) → void`

[text_server.cpp, строка 62](../source/servers/9ca9b406833d56.html#f1)

Регистрирует интерфейс [TextServer](type-TextServer.md).

<a id="entry-51488c66461a45"></a>

### `find_interface(name: String) → TextServer`

[text_server.cpp, строка 104](../source/servers/9ca9b406833d56.html#f5)

Модификаторы `const`

Находит интерфейс по его `name`.

<a id="entry-e53b755a3dca37"></a>

### `get_interface(idx: int) → TextServer`

[text_server.cpp, строка 99](../source/servers/9ca9b406833d56.html#f4)

Модификаторы `const`

Возвращает интерфейс, зарегистрированный по указанному индексу.

<a id="entry-f6da0020bc9b4b"></a>

### `get_interface_count() → int`

[text_server.cpp, строка 95](../source/servers/9ca9b406833d56.html#f3)

Модификаторы `const`

Возвращает количество зарегистрированных в данный момент интерфейсов.

<a id="entry-9fa9aa4c61c6ba"></a>

### `get_interfaces() → Dictionary[]`

[text_server.cpp, строка 117](../source/servers/9ca9b406833d56.html#f6)

Модификаторы `const`

Возвращает список доступных интерфейсов с индексом и именем каждого интерфейса.

<a id="entry-340694e11a94b2"></a>

### `get_primary_interface() → TextServer`

[text_server.h, строка 692](../source/servers/8fcbce955c7bf6.html#f14)

Модификаторы `const`

Возвращает основной интерфейс [TextServer](type-TextServer.md), используемый в данный момент.

<a id="entry-d1cec6abcf757c"></a>

### `remove_interface(interface: TextServer) → void`

[text_server.cpp, строка 77](../source/servers/9ca9b406833d56.html#f2)

Удаляет интерфейс. Все кэши шрифтов и сформированного текста должны быть освобождены перед удалением интерфейса.

<a id="entry-dcc60ddb6efcfd"></a>

### `set_primary_interface(index: TextServer) → void`

[text_server.cpp, строка 132](../source/servers/9ca9b406833d56.html#f7)

Устанавливает основной интерфейс [TextServer](type-TextServer.md).

## Сигналы

<a id="entry-58c8a8fccc733d"></a>

### `interface_added(interface_name: StringName)`

Выдается при добавлении нового интерфейса.

<a id="entry-440e09bb143d4f"></a>

### `interface_removed(interface_name: StringName)`

Выдается при удалении интерфейса.

## Реализация в исходниках

- [servers/text/text_server.cpp](../source/servers/9ca9b406833d56.html)
- [servers/text/text_server.h](../source/servers/8fcbce955c7bf6.html)
