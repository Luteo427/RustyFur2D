# KinematicCollision2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/KinematicCollision2D.xml)

Содержит данные о столкновениях при движении [PhysicsBody2D](type-PhysicsBody2D.md).

Содержит данные о столкновении из движения [PhysicsBody2D](type-PhysicsBody2D.md), обычно из `PhysicsBody2D.move_and_collide`. Когда [PhysicsBody2D](type-PhysicsBody2D.md) перемещается, он останавливается, если обнаруживает столкновение с другим телом. Если столкновение обнаружено, возвращается объект [KinematicCollision2D](type-KinematicCollision2D.md). 
Данные о столкновении включают в себя сталкивающийся объект, оставшееся движение и положение столкновения. Эти данные можно использовать для определения пользовательского ответа на столкновение.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-38354943055322"></a>

### `get_angle(up_direction: Vector2 = Vector2(0, -1)) → float`

[kinematic_collision_2d.cpp, строка 52](../source/scene/10e4dc56c558a6.html#f4)

Модификаторы `const`

Возвращает угол столкновения в соответствии с `up_direction`, который по умолчанию равен `Vector2.UP`. Это значение всегда положительно.

<a id="entry-68c655d5beea61"></a>

### `get_collider() → Object`

[kinematic_collision_2d.cpp, строка 70](../source/scene/10e4dc56c558a6.html#f7)

Модификаторы `const`

Возвращает прикрепленный [Object](type-Object.md) сталкивающегося тела.

<a id="entry-8fc6ce149528a8"></a>

### `get_collider_id() → int`

[kinematic_collision_2d.cpp, строка 78](../source/scene/10e4dc56c558a6.html#f8)

Модификаторы `const`

Возвращает уникальный идентификатор экземпляра прикрепленного [Object](type-Object.md) сталкивающегося тела. См. `Object.get_instance_id`.

<a id="entry-6e2ded1a42b2b3"></a>

### `get_collider_rid() → RID`

[kinematic_collision_2d.cpp, строка 82](../source/scene/10e4dc56c558a6.html#f9)

Модификаторы `const`

Возвращает [RID](type-RID.md) сталкивающегося тела, используемый [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-6773a43f056777"></a>

### `get_collider_shape() → Object`

[kinematic_collision_2d.cpp, строка 86](../source/scene/10e4dc56c558a6.html#f10)

Модификаторы `const`

Возвращает форму сталкивающегося тела.

<a id="entry-45480d4f8c2ded"></a>

### `get_collider_shape_index() → int`

[kinematic_collision_2d.cpp, строка 99](../source/scene/10e4dc56c558a6.html#f11)

Модификаторы `const`

Возвращает индекс формы сталкивающегося тела. См. [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-74332c7f14496c"></a>

### `get_collider_velocity() → Vector2`

[kinematic_collision_2d.cpp, строка 103](../source/scene/10e4dc56c558a6.html#f12)

Модификаторы `const`

Возвращает скорость сталкивающегося тела.

<a id="entry-41f7a9b550a39d"></a>

### `get_depth() → float`

[kinematic_collision_2d.cpp, строка 57](../source/scene/10e4dc56c558a6.html#f5)

Модификаторы `const`

Возвращает длину перекрытия сталкивающегося тела вдоль нормали столкновения.

<a id="entry-1a82aaec61c9e4"></a>

### `get_local_shape() → Object`

[kinematic_collision_2d.cpp, строка 61](../source/scene/10e4dc56c558a6.html#f6)

Модификаторы `const`

Возвращает форму столкновения движущегося объекта.

<a id="entry-a33200c25f62f5"></a>

### `get_normal() → Vector2`

[kinematic_collision_2d.cpp, строка 40](../source/scene/10e4dc56c558a6.html#f1)

Модификаторы `const`

Возвращает нормаль формы сталкивающегося тела в точке столкновения.

<a id="entry-3945438b1d0c42"></a>

### `get_position() → Vector2`

[kinematic_collision_2d.cpp, строка 36](../source/scene/10e4dc56c558a6.html#f0)

Модификаторы `const`

Возвращает точку столкновения в глобальных координатах.

<a id="entry-7f5ce80042ae0e"></a>

### `get_remainder() → Vector2`

[kinematic_collision_2d.cpp, строка 48](../source/scene/10e4dc56c558a6.html#f3)

Модификаторы `const`

Возвращает оставшийся вектор движения движущегося объекта.

<a id="entry-236e74851e55d1"></a>

### `get_travel() → Vector2`

[kinematic_collision_2d.cpp, строка 44](../source/scene/10e4dc56c558a6.html#f2)

Модификаторы `const`

Возвращает путь движущегося объекта до столкновения.

## Реализация в исходниках

- [scene/2d/physics/kinematic_collision_2d.cpp](../source/scene/10e4dc56c558a6.html)
