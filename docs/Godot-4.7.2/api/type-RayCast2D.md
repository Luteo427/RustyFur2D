# RayCast2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RayCast2D.xml)

Луч в 2D пространстве, используемый для нахождения первого объекта столкновения, который он пересекает.

Рейкаст представляет собой луч от начала до `target_position`, который находит ближайший объект на своём пути, если пересекает какой-либо объект.
[RayCast2D](type-RayCast2D.md) может игнорировать некоторые объекты, добавляя их в список исключений, заставляя отчёты об обнаружении игнорировать [Area2D](type-Area2D.md) (`collide_with_areas`) или [PhysicsBody2D](type-PhysicsBody2D.md) (`collide_with_bodies`), или настраивая физические слои.
[RayCast2D](type-RayCast2D.md) вычисляет пересечение в каждом физическом кадре и сохраняет результат до следующего физического кадра. Для немедленного рейкаста или если вы хотите настроить [RayCast2D](type-RayCast2D.md) несколько раз в одном физическом кадре, используйте `force_raycast_update`.
Чтобы охватить область двумерного пространства, можно аппроксимировать её несколькими [RayCast2D](type-RayCast2D.md) или использовать [ShapeCast2D](type-ShapeCast2D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Методы

<a id="entry-e265319a2684c1"></a>

### `add_exception(node: CollisionObject2D) → void`

[ray_cast_2d.cpp, строка 273](../source/scene/cefed3ceef7f1f.html#f21)

Добавляет исключение столкновений, чтобы луч не сообщал о столкновениях с указанным узлом `node`.

<a id="entry-fc55daf01695d7"></a>

### `add_exception_rid(rid: RID) → void`

[ray_cast_2d.cpp, строка 269](../source/scene/cefed3ceef7f1f.html#f20)

Добавляет исключение столкновений, чтобы луч не сообщал о столкновениях с указанным [RID](type-RID.md).

<a id="entry-56cb109967d557"></a>

### `clear_exceptions() → void`

[ray_cast_2d.cpp, строка 287](../source/scene/cefed3ceef7f1f.html#f24)

Удаляет все исключения столкновений для этого луча.

<a id="entry-b92de2d0f7230a"></a>

### `force_raycast_update() → void`

[ray_cast_2d.cpp, строка 265](../source/scene/cefed3ceef7f1f.html#f19)

Обновляет информацию о столкновении для луча немедленно, не дожидаясь следующего вызова `_physics_process`. Используйте этот метод, например, когда луч или его родительский элемент изменили состояние.
**Примечание:** `enabled` не обязательно должен быть `true`, чтобы это работало.

<a id="entry-68c655d5beea61"></a>

### `get_collider() → Object`

[ray_cast_2d.cpp, строка 80](../source/scene/cefed3ceef7f1f.html#f7)

Модификаторы `const`

Возвращает первый объект, пересекаемый лучом, или `null`, если ни один объект не пересекает луч (т.е. `is_colliding` возвращает `false`).
**Примечание:** Этот объект не обязательно является [CollisionObject2D](type-CollisionObject2D.md). Например, если луч пересекает [TileMapLayer](type-TileMapLayer.md), метод вернет экземпляр [TileMapLayer](type-TileMapLayer.md).

<a id="entry-6e2ded1a42b2b3"></a>

### `get_collider_rid() → RID`

[ray_cast_2d.cpp, строка 88](../source/scene/cefed3ceef7f1f.html#f8)

Модификаторы `const`

Возвращает [RID](type-RID.md) первого объекта, который пересекает луч, или пустой [RID](type-RID.md), если ни один объект не пересекает луч (т. е. `is_colliding` возвращает `false`).

<a id="entry-b4a4f7d3893ded"></a>

### `get_collider_shape() → int`

[ray_cast_2d.cpp, строка 92](../source/scene/cefed3ceef7f1f.html#f9)

Модификаторы `const`

Возвращает идентификатор формы первого объекта, который пересекает луч, или `0`, если ни один объект не пересекает луч (т. е. `is_colliding` возвращает `false`).
Чтобы получить узел пересекаемой формы для цели [CollisionObject2D](type-CollisionObject2D.md), используйте:



```gdscript
var target = get_collider() # CollisionObject2D.
var shape_id = get_collider_shape() # Индекс формы в коллайдере.
var owner_id = target.shape_find_owner(shape_id) # Идентификатор владельца в коллайдере.
var shape = target.shape_owner_get_owner(owner_id)
```




```csharp
var target = (CollisionObject2D)GetCollider(); // CollisionObject2D.
var shapeId = GetColliderShape(); // Индекс формы в коллайдере.
var ownerId = target.ShapeFindOwner(shapeId); // Идентификатор владельца в коллайдере.
var shape = target.ShapeOwnerGetOwner(ownerId);
```

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[ray_cast_2d.cpp, строка 70](../source/scene/cefed3ceef7f1f.html#f5)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-e7b1378f21da70"></a>

### `get_collision_normal() → Vector2`

[ray_cast_2d.cpp, строка 100](../source/scene/cefed3ceef7f1f.html#f11)

Модификаторы `const`

Возвращает нормаль формы пересекающегося объекта в точке столкновения, или `Vector2(0, 0)`, если луч начинается внутри формы и `hit_from_inside` равен `true`.
**Примечание:** Проверьте, что `is_colliding` возвращает `true` перед вызовом этого метода, чтобы убедиться, что возвращаемая нормаль является допустимой и актуальной.

<a id="entry-777ba6727affa7"></a>

### `get_collision_point() → Vector2`

[ray_cast_2d.cpp, строка 96](../source/scene/cefed3ceef7f1f.html#f10)

Модификаторы `const`

Возвращает точку столкновения, в которой луч пересекает ближайший объект в глобальной системе координат. Если `hit_from_inside` равен `true` и луч начинается внутри формы столкновения, эта функция вернет исходную точку луча.
**Примечание:** Проверьте, что `is_colliding` возвращает `true` перед вызовом этого метода, чтобы убедиться, что возвращаемая точка является допустимой и актуальной.

<a id="entry-639fcd9f98c501"></a>

### `is_colliding() → bool`

[ray_cast_2d.cpp, строка 76](../source/scene/cefed3ceef7f1f.html#f6)

Модификаторы `const`

Возвращает, пересекается ли какой-либо объект с вектором луча (с учетом длины вектора).

<a id="entry-09a9ecb699341f"></a>

### `remove_exception(node: CollisionObject2D) → void`

[ray_cast_2d.cpp, строка 282](../source/scene/cefed3ceef7f1f.html#f23)

Удаляет исключение столкновений, чтобы луч мог сообщать о столкновениях с указанным `node`.

<a id="entry-875ba20e776de2"></a>

### `remove_exception_rid(rid: RID) → void`

[ray_cast_2d.cpp, строка 278](../source/scene/cefed3ceef7f1f.html#f22)

Удаляет исключение столкновений, чтобы луч мог сообщать о столкновениях с указанным [RID](type-RID.md).

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[ray_cast_2d.cpp, строка 58](../source/scene/cefed3ceef7f1f.html#f4)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

## Свойства

<a id="entry-6d30d4c6bc3179"></a>

### `collide_with_areas`

Тип `bool` · Запись `set_collide_with_areas` · Чтение `is_collide_with_areas_enabled` · По умолчанию `false`

Если `true`, будут сообщаться столкновения с [Area2D](type-Area2D.md).

<a id="entry-cc084435b940bc"></a>

### `collide_with_bodies`

Тип `bool` · Запись `set_collide_with_bodies` · Чтение `is_collide_with_bodies_enabled` · По умолчанию `true`

Если `true`, будут сообщаться столкновения с [PhysicsBody2D](type-PhysicsBody2D.md).

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Маска столкновений луча. Будут обнаружены только объекты, находящиеся хотя бы в одном слое столкновений, включенном в маске. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `true`, будут сообщаться столкновения.

<a id="entry-25cccb8b6d90e2"></a>

### `exclude_parent`

Тип `bool` · Запись `set_exclude_parent_body` · Чтение `get_exclude_parent_body` · По умолчанию `true`

Если `true`, этот луч не будет сообщать о столкновениях с родительским узлом. Это свойство действует только в том случае, если родительский узел — [CollisionObject2D](type-CollisionObject2D.md). См. также `Node.get_parent` и `add_exception`.

<a id="entry-d67631cc104f2e"></a>

### `hit_from_inside`

Тип `bool` · Запись `set_hit_from_inside` · Чтение `is_hit_from_inside_enabled` · По умолчанию `false`

Если `true`, луч обнаружит попадание при запуске внутри фигур. В этом случае нормаль столкновения будет `Vector2(0, 0)`. Не влияет на вогнутые полигоны фигуры.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector2` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector2(0, 50)`

Точка назначения луча относительно `Node2D.position` этого луча.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[ray_cast_2d.cpp, строка 104](../source/scene/cefed3ceef7f1f.html#f12)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[ray_cast_2d.cpp, строка 115](../source/scene/cefed3ceef7f1f.html#f13)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-714e8b81e331dc"></a>

### `set_target_position(local_point: Vector2) → void`

[ray_cast_2d.cpp, строка 39](../source/scene/cefed3ceef7f1f.html#f0)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9aa881a9d5e77"></a>

### `get_target_position() → Vector2`

[ray_cast_2d.cpp, строка 46](../source/scene/cefed3ceef7f1f.html#f1)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[ray_cast_2d.cpp, строка 50](../source/scene/cefed3ceef7f1f.html#f2)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[ray_cast_2d.cpp, строка 54](../source/scene/cefed3ceef7f1f.html#f3)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075d4bc2382503"></a>

### `set_exclude_parent_body(mask: bool) → void`

[ray_cast_2d.cpp, строка 119](../source/scene/cefed3ceef7f1f.html#f14)

Записывает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72b8230f83d31a"></a>

### `get_exclude_parent_body() → bool`

[ray_cast_2d.cpp, строка 139](../source/scene/cefed3ceef7f1f.html#f15)

Возвращает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[ray_cast_2d.cpp, строка 298](../source/scene/cefed3ceef7f1f.html#f25)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[ray_cast_2d.cpp, строка 302](../source/scene/cefed3ceef7f1f.html#f26)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[ray_cast_2d.cpp, строка 306](../source/scene/cefed3ceef7f1f.html#f27)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[ray_cast_2d.cpp, строка 310](../source/scene/cefed3ceef7f1f.html#f28)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3c62a3a68264"></a>

### `set_hit_from_inside(enable: bool) → void`

[ray_cast_2d.cpp, строка 314](../source/scene/cefed3ceef7f1f.html#f29)

Записывает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aafb6abcbb0de7"></a>

### `is_hit_from_inside_enabled() → bool`

[ray_cast_2d.cpp, строка 318](../source/scene/cefed3ceef7f1f.html#f30)

Возвращает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/ray_cast_2d.cpp](../source/scene/cefed3ceef7f1f.html)
