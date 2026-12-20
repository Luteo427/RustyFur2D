# PhysicsTestMotionResult2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsTestMotionResult2D.xml)

Описывает результат движения и столкновения из `PhysicsServer2D.body_test_motion`.

Описывает результат движения и столкновения из `PhysicsServer2D.body_test_motion`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-68c655d5beea61"></a>

### `get_collider() → Object`

[physics_server_2d.cpp, строка 576](../source/servers/4bda34a7f5e967.html#f37)

Модификаторы `const`

Возвращает прикрепленный [Object](type-Object.md) сталкивающегося тела, если столкновение произошло.

<a id="entry-8fc6ce149528a8"></a>

### `get_collider_id() → int`

[physics_server_2d.cpp, строка 568](../source/servers/4bda34a7f5e967.html#f35)

Модификаторы `const`

Возвращает уникальный идентификатор экземпляра [Object](type-Object.md), прикрепленного к сталкивающемуся телу, если столкновение произошло. См. `Object.get_instance_id`.

<a id="entry-6e2ded1a42b2b3"></a>

### `get_collider_rid() → RID`

[physics_server_2d.cpp, строка 572](../source/servers/4bda34a7f5e967.html#f36)

Модификаторы `const`

Возвращает [RID](type-RID.md) сталкивающегося тела, используемый [PhysicsServer2D](type-PhysicsServer2D.md), если столкновение произошло.

<a id="entry-b4a4f7d3893ded"></a>

### `get_collider_shape() → int`

[physics_server_2d.cpp, строка 580](../source/servers/4bda34a7f5e967.html#f38)

Модификаторы `const`

Возвращает индекс формы сталкивающегося тела, если столкновение произошло. См. [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-74332c7f14496c"></a>

### `get_collider_velocity() → Vector2`

[physics_server_2d.cpp, строка 564](../source/servers/4bda34a7f5e967.html#f34)

Модификаторы `const`

Возвращает скорость сталкивающегося тела, если столкновение произошло.

<a id="entry-61944993d1e968"></a>

### `get_collision_depth() → float`

[physics_server_2d.cpp, строка 588](../source/servers/4bda34a7f5e967.html#f40)

Модификаторы `const`

Возвращает длину перекрытия вдоль нормали столкновения, если столкновение произошло.

<a id="entry-fd79ddb0c59d8f"></a>

### `get_collision_local_shape() → int`

[physics_server_2d.cpp, строка 584](../source/servers/4bda34a7f5e967.html#f39)

Модификаторы `const`

Возвращает форму столкновения движущегося объекта, если столкновение произошло.

<a id="entry-e7b1378f21da70"></a>

### `get_collision_normal() → Vector2`

[physics_server_2d.cpp, строка 560](../source/servers/4bda34a7f5e967.html#f33)

Модификаторы `const`

Возвращает нормаль формы сталкивающегося тела в точке столкновения, если столкновение произошло.

<a id="entry-777ba6727affa7"></a>

### `get_collision_point() → Vector2`

[physics_server_2d.cpp, строка 556](../source/servers/4bda34a7f5e967.html#f32)

Модификаторы `const`

Возвращает точку столкновения в глобальных координатах, если столкновение произошло.

<a id="entry-a4760fef5b39fe"></a>

### `get_collision_safe_fraction() → float`

[physics_server_2d.cpp, строка 592](../source/servers/4bda34a7f5e967.html#f41)

Модификаторы `const`

Возвращает максимальную долю движения, которая может происходить без столкновения, между `0` и `1`.

<a id="entry-0951c5f5ca6215"></a>

### `get_collision_unsafe_fraction() → float`

[physics_server_2d.cpp, строка 596](../source/servers/4bda34a7f5e967.html#f42)

Модификаторы `const`

Возвращает минимальную долю движения, необходимую для столкновения, если столкновение произошло, между `0` и `1`.

<a id="entry-7f5ce80042ae0e"></a>

### `get_remainder() → Vector2`

[physics_server_2d.cpp, строка 552](../source/servers/4bda34a7f5e967.html#f31)

Модификаторы `const`

Возвращает оставшийся вектор движения движущегося объекта.

<a id="entry-236e74851e55d1"></a>

### `get_travel() → Vector2`

[physics_server_2d.cpp, строка 548](../source/servers/4bda34a7f5e967.html#f30)

Модификаторы `const`

Возвращает путь движущегося объекта до столкновения.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
