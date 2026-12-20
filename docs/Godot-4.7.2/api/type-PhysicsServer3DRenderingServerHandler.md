# PhysicsServer3DRenderingServerHandler

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer3DRenderingServerHandler.xml)

Класс, используемый для предоставления `PhysicsServer3DExtension._soft_body_update_rendering_server` обработчика рендеринга для мягких тел.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0f664fda3ab97e"></a>

### `_set_aabb(aabb: AABB) → void`

Модификаторы `virtual required`

Вызывается [PhysicsServer3D](type-PhysicsServer3D.md) для установки ограничивающей рамки для [SoftBody3D](type-SoftBody3D.md).

<a id="entry-298955bbec09c0"></a>

### `_set_normal(vertex_id: int, normal: Vector3) → void`

Модификаторы `virtual required`

Вызывается [PhysicsServer3D](type-PhysicsServer3D.md) для установки нормали для вершины [SoftBody3D](type-SoftBody3D.md) по индексу, указанному `vertex_id`.
**Примечание:** Параметр `normal` имел тип `const void*` до Godot 4.2.

<a id="entry-3ff3cde91f5625"></a>

### `_set_vertex(vertex_id: int, vertex: Vector3) → void`

Модификаторы `virtual required`

Вызывается [PhysicsServer3D](type-PhysicsServer3D.md) для установки позиции вершины [SoftBody3D](type-SoftBody3D.md) по индексу, указанному `vertex_id`.
**Примечание:** Параметр `vertex` имел тип `const void*` до Godot 4.2.

<a id="entry-1fb0496121f9a3"></a>

### `set_aabb(aabb: AABB) → void`

[physics_server_3d.cpp, строка 43](../source/servers/6bde356ac604ae.html#f2)

Устанавливает ограничивающую рамку для [SoftBody3D](type-SoftBody3D.md).

<a id="entry-de708c1e29a2b4"></a>

### `set_normal(vertex_id: int, normal: Vector3) → void`

[physics_server_3d.cpp, строка 40](../source/servers/6bde356ac604ae.html#f1)

Устанавливает нормаль для вершины [SoftBody3D](type-SoftBody3D.md) по индексу, указанному `vertex_id`.

<a id="entry-5b5bfea407aa83"></a>

### `set_vertex(vertex_id: int, vertex: Vector3) → void`

[physics_server_3d.cpp, строка 37](../source/servers/6bde356ac604ae.html#f0)

Устанавливает положение вершины [SoftBody3D](type-SoftBody3D.md) по индексу, указанному параметром `vertex_id`.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
