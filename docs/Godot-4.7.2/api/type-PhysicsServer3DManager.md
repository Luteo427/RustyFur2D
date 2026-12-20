# PhysicsServer3DManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer3DManager.xml)

Синглтон для управления реализациями [PhysicsServer3D](type-PhysicsServer3D.md).

[PhysicsServer3DManager](type-PhysicsServer3DManager.md) — это API для регистрации реализаций [PhysicsServer3D](type-PhysicsServer3D.md) и для установки реализации по умолчанию.
**Примечание:** Невозможно переключать физические серверы во время выполнения. Этот класс используется только при запуске на уровне инициализации сервера, самим Godot и, возможно, GDExtensions.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-46f0d5545e9a89"></a>

### `register_server(name: String, create_callback: Callable) → void`

[physics_server_3d.cpp, строка 1184](../source/servers/6bde356ac604ae.html#f57)

Зарегистрируйте реализацию [PhysicsServer3D](type-PhysicsServer3D.md), передав `name` и [Callable](type-Callable.md), который возвращает объект [PhysicsServer3D](type-PhysicsServer3D.md).

<a id="entry-870a4c61ce7955"></a>

### `set_default_server(name: String, priority: int) → void`

[physics_server_3d.cpp, строка 1191](../source/servers/6bde356ac604ae.html#f58)

Установите реализацию [PhysicsServer3D](type-PhysicsServer3D.md) по умолчанию на ту, которая определена `name`, если `priority` больше приоритета текущей реализации по умолчанию.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
