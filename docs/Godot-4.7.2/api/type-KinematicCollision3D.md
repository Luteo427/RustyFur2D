# KinematicCollision3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/KinematicCollision3D.xml)

Содержит данные о столкновениях при движении [PhysicsBody3D](type-PhysicsBody3D.md).

Содержит данные о столкновении из движения [PhysicsBody3D](type-PhysicsBody3D.md), обычно из `PhysicsBody3D.move_and_collide`. Когда [PhysicsBody3D](type-PhysicsBody3D.md) перемещается, он останавливается, если обнаруживает столкновение с другим телом. Если столкновение обнаружено, возвращается объект [KinematicCollision3D](type-KinematicCollision3D.md). 
Данные о столкновении включают в себя сталкивающийся объект, оставшееся движение и позицию столкновения. Эти данные можно использовать для определения пользовательского ответа на столкновение.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-00c1dbbf9c9768"></a>

### `get_angle(collision_index: int = 0, up_direction: Vector3 = Vector3(0, 1, 0)) → float`

[kinematic_collision_3d.cpp, строка 62](../source/scene/de40830399fbe0.html#f6)

Модификаторы `const`

Возвращает угол столкновения в соответствии с `up_direction`, который по умолчанию равен `Vector3.UP`. Это значение всегда положительно.

<a id="entry-a62359ee4c85b9"></a>

### `get_collider(collision_index: int = 0) → Object`

[kinematic_collision_3d.cpp, строка 78](../source/scene/de40830399fbe0.html#f8)

Модификаторы `const`

Возвращает прикрепленный к сталкивающемуся телу [Object](type-Object.md) с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-eb09f8d08c305a"></a>

### `get_collider_id(collision_index: int = 0) → int`

[kinematic_collision_3d.cpp, строка 87](../source/scene/de40830399fbe0.html#f9)

Модификаторы `const`

Возвращает уникальный идентификатор экземпляра [Object](type-Object.md), прикрепленного к сталкивающемуся телу, с учетом индекса столкновения (по умолчанию — самое глубокое столкновение). См. `Object.get_instance_id`.

<a id="entry-03255dafaa432a"></a>

### `get_collider_rid(collision_index: int = 0) → RID`

[kinematic_collision_3d.cpp, строка 92](../source/scene/de40830399fbe0.html#f10)

Модификаторы `const`

Возвращает [RID](type-RID.md) сталкивающегося тела, используемый [PhysicsServer3D](type-PhysicsServer3D.md), с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-7f6cc2cd54a3a2"></a>

### `get_collider_shape(collision_index: int = 0) → Object`

[kinematic_collision_3d.cpp, строка 97](../source/scene/de40830399fbe0.html#f11)

Модификаторы `const`

Возвращает форму сталкивающегося тела с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-1700309837940f"></a>

### `get_collider_shape_index(collision_index: int = 0) → int`

[kinematic_collision_3d.cpp, строка 110](../source/scene/de40830399fbe0.html#f12)

Модификаторы `const`

Возвращает индекс формы сталкивающегося тела, заданный индексом столкновения (по умолчанию — самое глубокое столкновение). См. [CollisionObject3D](type-CollisionObject3D.md).

<a id="entry-d6a2f1e63cc008"></a>

### `get_collider_velocity(collision_index: int = 0) → Vector3`

[kinematic_collision_3d.cpp, строка 115](../source/scene/de40830399fbe0.html#f13)

Модификаторы `const`

Возвращает скорость сталкивающегося тела по индексу столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-d0c92939ae1c88"></a>

### `get_collision_count() → int`

[kinematic_collision_3d.cpp, строка 44](../source/scene/de40830399fbe0.html#f2)

Модификаторы `const`

Возвращает количество обнаруженных столкновений.

<a id="entry-41f7a9b550a39d"></a>

### `get_depth() → float`

[kinematic_collision_3d.cpp, строка 48](../source/scene/de40830399fbe0.html#f3)

Модификаторы `const`

Возвращает длину перекрытия сталкивающегося тела вдоль нормали столкновения.

<a id="entry-fc07fd42a5162e"></a>

### `get_local_shape(collision_index: int = 0) → Object`

[kinematic_collision_3d.cpp, строка 68](../source/scene/de40830399fbe0.html#f7)

Модификаторы `const`

Возвращает форму столкновения движущегося объекта с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-8eeb6e1ca53999"></a>

### `get_normal(collision_index: int = 0) → Vector3`

[kinematic_collision_3d.cpp, строка 57](../source/scene/de40830399fbe0.html#f5)

Модификаторы `const`

Возвращает нормаль формы сталкивающегося тела в точке столкновения с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-23dd9e94abac24"></a>

### `get_position(collision_index: int = 0) → Vector3`

[kinematic_collision_3d.cpp, строка 52](../source/scene/de40830399fbe0.html#f4)

Модификаторы `const`

Возвращает точку столкновения в глобальных координатах с учетом индекса столкновения (по умолчанию — самое глубокое столкновение).

<a id="entry-80ac42ee736777"></a>

### `get_remainder() → Vector3`

[kinematic_collision_3d.cpp, строка 40](../source/scene/de40830399fbe0.html#f1)

Модификаторы `const`

Возвращает оставшийся вектор движения движущегося объекта.

<a id="entry-3bf7c5fd9a7cde"></a>

### `get_travel() → Vector3`

[kinematic_collision_3d.cpp, строка 36](../source/scene/de40830399fbe0.html#f0)

Модификаторы `const`

Возвращает путь движущегося объекта до столкновения.

## Реализация в исходниках

- [scene/3d/physics/kinematic_collision_3d.cpp](../source/scene/de40830399fbe0.html)
