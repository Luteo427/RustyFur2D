# NavigationServer2DManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationServer2DManager.xml)

Синглтон для управления реализациями [NavigationServer2D](type-NavigationServer2D.md).

[NavigationServer2DManager](type-NavigationServer2DManager.md) — это API для регистрации реализаций [NavigationServer2D](type-NavigationServer2D.md) и установки реализации по умолчанию.
**Примечание:** Переключение серверов во время выполнения невозможно. Этот класс используется только при запуске на уровне инициализации сервера.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-46f0d5545e9a89"></a>

### `register_server(name: String, create_callback: Callable) → void`

[navigation_server_2d.cpp, строка 606](../source/servers/a39199a5f11863.html#f64)

Регистрирует реализацию [NavigationServer2D](type-NavigationServer2D.md), передав `name` и [Callable](type-Callable.md), который возвращает объект [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-870a4c61ce7955"></a>

### `set_default_server(name: String, priority: int) → void`

[navigation_server_2d.cpp, строка 612](../source/servers/a39199a5f11863.html#f65)

Устанавливает реализацию [NavigationServer2D](type-NavigationServer2D.md) по умолчанию на ту, которая указана в `name`, если `priority` выше приоритета текущей реализации по умолчанию.

## Реализация в исходниках

- [servers/navigation_2d/navigation_server_2d.cpp](../source/servers/a39199a5f11863.html)
