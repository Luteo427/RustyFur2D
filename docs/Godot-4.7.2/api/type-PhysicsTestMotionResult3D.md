# PhysicsTestMotionResult3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsTestMotionResult3D.xml)

Описывает результат движения и столкновения из `PhysicsServer3D.body_test_motion`.

Описывает результат движения и столкновения из `PhysicsServer3D.body_test_motion`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-a62359ee4c85b9"></a>

### `get_collider(collision_index: int = 0) → Object`

[physics_server_3d.cpp, строка 621](../source/servers/6bde356ac604ae.html#f44)

Модификаторы `const`

Возвращает прикрепленный к сталкивающемуся телу [Object](type-Object.md) с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-eb09f8d08c305a"></a>

### `get_collider_id(collision_index: int = 0) → int`

[physics_server_3d.cpp, строка 611](../source/servers/6bde356ac604ae.html#f42)

Модификаторы `const`

Возвращает уникальный идентификатор экземпляра прикрепленного [Object](type-Object.md) сталкивающегося тела, заданный индексом столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло. См. `Object.get_instance_id`.

<a id="entry-03255dafaa432a"></a>

### `get_collider_rid(collision_index: int = 0) → RID`

[physics_server_3d.cpp, строка 616](../source/servers/6bde356ac604ae.html#f43)

Модификаторы `const`

Возвращает [RID](type-RID.md) сталкивающегося тела, используемый [PhysicsServer3D](type-PhysicsServer3D.md) с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-1374c83637af14"></a>

### `get_collider_shape(collision_index: int = 0) → int`

[physics_server_3d.cpp, строка 626](../source/servers/6bde356ac604ae.html#f45)

Модификаторы `const`

Возвращает индекс формы сталкивающегося тела, заданный индексом столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло. См. [CollisionObject3D](type-CollisionObject3D.md).

<a id="entry-d6a2f1e63cc008"></a>

### `get_collider_velocity(collision_index: int = 0) → Vector3`

[physics_server_3d.cpp, строка 606](../source/servers/6bde356ac604ae.html#f41)

Модификаторы `const`

Возвращает скорость сталкивающегося тела с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-d0c92939ae1c88"></a>

### `get_collision_count() → int`

[physics_server_3d.cpp, строка 592](../source/servers/6bde356ac604ae.html#f38)

Модификаторы `const`

Возвращает количество обнаруженных столкновений.

<a id="entry-d93f65d8005197"></a>

### `get_collision_depth(collision_index: int = 0) → float`

[physics_server_3d.cpp, строка 636](../source/servers/6bde356ac604ae.html#f47)

Модификаторы `const`

Возвращает длину перекрытия вдоль нормали столкновения с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-a451982b461cb0"></a>

### `get_collision_local_shape(collision_index: int = 0) → int`

[physics_server_3d.cpp, строка 631](../source/servers/6bde356ac604ae.html#f46)

Модификаторы `const`

Возвращает форму столкновения движущегося объекта с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-dfbe5f7a1f1202"></a>

### `get_collision_normal(collision_index: int = 0) → Vector3`

[physics_server_3d.cpp, строка 601](../source/servers/6bde356ac604ae.html#f40)

Модификаторы `const`

Возвращает нормаль формы сталкивающегося тела в точке столкновения с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-61f16a567d6d4b"></a>

### `get_collision_point(collision_index: int = 0) → Vector3`

[physics_server_3d.cpp, строка 596](../source/servers/6bde356ac604ae.html#f39)

Модификаторы `const`

Возвращает точку столкновения в глобальных координатах с учетом индекса столкновения (по умолчанию — самое глубокое столкновение), если столкновение произошло.

<a id="entry-a4760fef5b39fe"></a>

### `get_collision_safe_fraction() → float`

[physics_server_3d.cpp, строка 584](../source/servers/6bde356ac604ae.html#f36)

Модификаторы `const`

Возвращает максимальную долю движения, которая может происходить без столкновения, между `0` и `1`.

<a id="entry-0951c5f5ca6215"></a>

### `get_collision_unsafe_fraction() → float`

[physics_server_3d.cpp, строка 588](../source/servers/6bde356ac604ae.html#f37)

Модификаторы `const`

Возвращает минимальную долю движения, необходимую для столкновения, если столкновение произошло, между `0` и `1`.

<a id="entry-80ac42ee736777"></a>

### `get_remainder() → Vector3`

[physics_server_3d.cpp, строка 580](../source/servers/6bde356ac604ae.html#f35)

Модификаторы `const`

Возвращает оставшийся вектор движения движущегося объекта.

<a id="entry-3bf7c5fd9a7cde"></a>

### `get_travel() → Vector3`

[physics_server_3d.cpp, строка 576](../source/servers/6bde356ac604ae.html#f34)

Модификаторы `const`

Возвращает путь движущегося объекта до столкновения.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
