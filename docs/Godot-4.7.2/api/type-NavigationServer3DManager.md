# NavigationServer3DManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationServer3DManager.xml)

Синглтон для управления реализациями [NavigationServer3D](type-NavigationServer3D.md).

[NavigationServer3DManager](type-NavigationServer3DManager.md) — это API для регистрации реализаций [NavigationServer3D](type-NavigationServer3D.md) и установки реализации по умолчанию.
**Примечание:** Переключение серверов во время выполнения невозможно. Этот класс используется только при запуске на уровне инициализации сервера.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-46f0d5545e9a89"></a>

### `register_server(name: String, create_callback: Callable) → void`

[navigation_server_3d.cpp, строка 1089](../source/servers/0881e5873ac720.html#f91)

Регистрирует реализацию [NavigationServer3D](type-NavigationServer3D.md), передав `name` и [Callable](type-Callable.md), которая возвращает объект [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-870a4c61ce7955"></a>

### `set_default_server(name: String, priority: int) → void`

[navigation_server_3d.cpp, строка 1095](../source/servers/0881e5873ac720.html#f92)

Устанавливает реализацию [NavigationServer3D](type-NavigationServer3D.md) по умолчанию на ту, которая указана в `name`, если `priority` выше приоритета текущей реализации по умолчанию.

## Реализация в исходниках

- [servers/navigation_3d/navigation_server_3d.cpp](../source/servers/0881e5873ac720.html)
