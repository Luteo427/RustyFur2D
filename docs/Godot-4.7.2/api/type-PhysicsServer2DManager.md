# PhysicsServer2DManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer2DManager.xml)

Синглтон для управления реализациями [PhysicsServer2D](type-PhysicsServer2D.md).

[PhysicsServer2DManager](type-PhysicsServer2DManager.md) — это API для регистрации реализаций [PhysicsServer2D](type-PhysicsServer2D.md) и для установки реализации по умолчанию.
**Примечание:** Невозможно переключать физические серверы во время выполнения. Этот класс используется только при запуске на уровне инициализации сервера, самим Godot и, возможно, GDExtensions.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-46f0d5545e9a89"></a>

### `register_server(name: String, create_callback: Callable) → void`

[physics_server_2d.cpp, строка 950](../source/servers/4bda34a7f5e967.html#f51)

Зарегистрируйте реализацию [PhysicsServer2D](type-PhysicsServer2D.md), передав `name` и [Callable](type-Callable.md), который возвращает объект [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-870a4c61ce7955"></a>

### `set_default_server(name: String, priority: int) → void`

[physics_server_2d.cpp, строка 957](../source/servers/4bda34a7f5e967.html#f52)

Установите реализацию [PhysicsServer2D](type-PhysicsServer2D.md) по умолчанию на ту, которая определена `name`, если `priority` больше приоритета текущей реализации по умолчанию.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
