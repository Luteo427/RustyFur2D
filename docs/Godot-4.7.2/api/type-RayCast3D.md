# RayCast3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RayCast3D.xml)

Луч в 3D пространстве, используемый для нахождения первого объекта столкновения, который он пересекает.

Raycast представляет собой луч от его начала до `target_position`, который находит ближайший объект на своем пути, если он пересекает какой-либо.
[RayCast3D](type-RayCast3D.md) может игнорировать некоторые объекты, добавляя их в список исключений, заставляя свой отчет об обнаружении игнорировать [Area3D](type-Area3D.md) (`collide_with_areas`) или [PhysicsBody3D](type-PhysicsBody3D.md) (`collide_with_bodies`), или настраивая физические слои.
[RayCast3D](type-RayCast3D.md) вычисляет пересечение в каждом физическом кадре и сохраняет результат до следующего физического кадра. Для немедленного raycast или если вы хотите настроить [RayCast3D](type-RayCast3D.md) несколько раз в одном физическом кадре, используйте `force_raycast_update`.
Чтобы охватить область трехмерного пространства, вы можете аппроксимировать область несколькими [RayCast3D](type-RayCast3D.md) или использовать [ShapeCast3D](type-ShapeCast3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Ray-casting](../manual/tutorials/physics/ray-casting.html)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Методы

<a id="entry-8e84a84a2961b6"></a>

### `add_exception(node: CollisionObject3D) → void`

[ray_cast_3d.cpp, строка 272](../source/scene/781a698759d0a5.html#f21)

Добавляет исключение столкновений, чтобы луч не сообщал о столкновениях с указанным узлом `node`.

<a id="entry-fc55daf01695d7"></a>

### `add_exception_rid(rid: RID) → void`

[ray_cast_3d.cpp, строка 268](../source/scene/781a698759d0a5.html#f20)

Добавляет исключение столкновений, чтобы луч не сообщал о столкновениях с указанным [RID](type-RID.md).

<a id="entry-56cb109967d557"></a>

### `clear_exceptions() → void`

[ray_cast_3d.cpp, строка 286](../source/scene/781a698759d0a5.html#f24)

Удаляет все исключения столкновений для этого луча.

<a id="entry-b92de2d0f7230a"></a>

### `force_raycast_update() → void`

[ray_cast_3d.cpp, строка 264](../source/scene/781a698759d0a5.html#f19)

Обновляет информацию о столкновении для луча немедленно, не дожидаясь следующего вызова `_physics_process`. Используйте этот метод, например, когда луч или его родительский элемент изменили состояние.
**Примечание:** `enabled` не обязательно должен быть `true`, чтобы это работало.

<a id="entry-68c655d5beea61"></a>

### `get_collider() → Object`

[ray_cast_3d.cpp, строка 87](../source/scene/781a698759d0a5.html#f7)

Модификаторы `const`

Возвращает первый объект, который пересекает луч, или `null`, если ни один объект не пересекает луч (т. е. `is_colliding` возвращает `false`).
**Примечание:** Этот объект не обязательно является [CollisionObject3D](type-CollisionObject3D.md). Например, если луч пересекает [CSGShape3D](type-CSGShape3D.md) или [GridMap](type-GridMap.md), метод вернет экземпляр [CSGShape3D](type-CSGShape3D.md) или [GridMap](type-GridMap.md).

<a id="entry-6e2ded1a42b2b3"></a>

### `get_collider_rid() → RID`

[ray_cast_3d.cpp, строка 95](../source/scene/781a698759d0a5.html#f8)

Модификаторы `const`

Возвращает [RID](type-RID.md) первого объекта, который пересекает луч, или пустой [RID](type-RID.md), если ни один объект не пересекает луч (т. е. `is_colliding` возвращает `false`).

<a id="entry-b4a4f7d3893ded"></a>

### `get_collider_shape() → int`

[ray_cast_3d.cpp, строка 99](../source/scene/781a698759d0a5.html#f9)

Модификаторы `const`

Возвращает идентификатор формы первого объекта, который пересекает луч, или `0`, если ни один объект не пересекает луч (т. е. `is_colliding` возвращает `false`).
Чтобы получить узел пересекаемой формы для цели [CollisionObject3D](type-CollisionObject3D.md), используйте:



```gdscript
var target = get_collider() # A CollisionObject3D.
var shape_id = get_collider_shape() # Индекс формы в коллайдере.
var owner_id = target.shape_find_owner(shape_id) # Идентификатор владельца в коллайдере.
var shape = target.shape_owner_get_owner(owner_id)
```




```csharp
var target = (CollisionObject3D)GetCollider(); // A CollisionObject3D.
var shapeId = GetColliderShape(); // Индекс формы в коллайдере.
var ownerId = target.ShapeFindOwner(shapeId); // Идентификатор владельца в коллайдере.
var shape = target.ShapeOwnerGetOwner(ownerId);
```

<a id="entry-4d8a7258fbd3fd"></a>

### `get_collision_face_index() → int`

[ray_cast_3d.cpp, строка 111](../source/scene/781a698759d0a5.html#f12)

Модификаторы `const`

Возвращает индекс грани объекта столкновения в точке столкновения или `-1`, если фигура, пересекающая луч, не является [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md).

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[ray_cast_3d.cpp, строка 77](../source/scene/781a698759d0a5.html#f5)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-6625106e7341e6"></a>

### `get_collision_normal() → Vector3`

[ray_cast_3d.cpp, строка 107](../source/scene/781a698759d0a5.html#f11)

Модификаторы `const`

Возвращает нормаль формы пересекающегося объекта в точке столкновения или `Vector3(0, 0, 0)`, если луч начинается внутри формы и `hit_from_inside` равен `true`.
**Примечание:** Проверьте, что `is_colliding` возвращает `true` перед вызовом этого метода, чтобы убедиться, что возвращаемая нормаль является допустимой и актуальной.

<a id="entry-99093f4b7d5649"></a>

### `get_collision_point() → Vector3`

[ray_cast_3d.cpp, строка 103](../source/scene/781a698759d0a5.html#f10)

Модификаторы `const`

Возвращает точку столкновения, в которой луч пересекает ближайший объект в глобальной системе координат. Если `hit_from_inside` равен `true` и луч начинается внутри формы столкновения, эта функция вернет исходную точку луча.
**Примечание:** Проверьте, что `is_colliding` возвращает `true` перед вызовом этого метода, чтобы убедиться, что возвращаемая точка является допустимой и актуальной.

<a id="entry-639fcd9f98c501"></a>

### `is_colliding() → bool`

[ray_cast_3d.cpp, строка 83](../source/scene/781a698759d0a5.html#f6)

Модификаторы `const`

Возвращает, пересекается ли какой-либо объект с вектором луча (с учетом длины вектора).

<a id="entry-d6859e58214420"></a>

### `remove_exception(node: CollisionObject3D) → void`

[ray_cast_3d.cpp, строка 281](../source/scene/781a698759d0a5.html#f23)

Удаляет исключение столкновений, чтобы луч мог сообщать о столкновениях с указанным `node`.

<a id="entry-875ba20e776de2"></a>

### `remove_exception_rid(rid: RID) → void`

[ray_cast_3d.cpp, строка 277](../source/scene/781a698759d0a5.html#f22)

Удаляет исключение столкновений, чтобы луч мог сообщать о столкновениях с указанным [RID](type-RID.md).

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[ray_cast_3d.cpp, строка 65](../source/scene/781a698759d0a5.html#f4)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

## Свойства

<a id="entry-6d30d4c6bc3179"></a>

### `collide_with_areas`

Тип `bool` · Запись `set_collide_with_areas` · Чтение `is_collide_with_areas_enabled` · По умолчанию `false`

Если `true`, будут сообщаться о столкновениях с [Area3D](type-Area3D.md)-ми.

<a id="entry-cc084435b940bc"></a>

### `collide_with_bodies`

Тип `bool` · Запись `set_collide_with_bodies` · Чтение `is_collide_with_bodies_enabled` · По умолчанию `true`

Если `true`, будут сообщаться о столкновениях с [PhysicsBody3D](type-PhysicsBody3D.md)-ми.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Маска столкновений луча. Будут обнаружены только объекты, находящиеся хотя бы в одном слое столкновений, включенном в маске. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-68b858c29c8653"></a>

### `debug_shape_custom_color`

Тип `Color` · Запись `set_debug_shape_custom_color` · Чтение `get_debug_shape_custom_color` · По умолчанию `Color(0, 0, 0, 1)`

Пользовательский цвет, используемый для рисования фигуры в редакторе и во время выполнения, если **Видимые формы столкновения** включены в меню **Отладка**. Этот цвет будет выделен во время выполнения, если [RayCast3D](type-RayCast3D.md) сталкивается с чем-то.
Если установлено значение `Цвет(0.0, 0.0, 0.0)` (по умолчанию), используется цвет, заданный в `ProjectSettings.debug/shapes/collision/shape_color`.

<a id="entry-1fb4e2cdded95a"></a>

### `debug_shape_thickness`

Тип `int` · Запись `set_debug_shape_thickness` · Чтение `get_debug_shape_thickness` · По умолчанию `2`

Если установлено значение `1`, в качестве отладочной формы используется линия. В противном случае рисуется усеченная пирамида для представления [RayCast3D](type-RayCast3D.md). Требует включения **Visible Collision Shapes** в меню **Debug**, чтобы отладочная форма была видна во время выполнения.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `true`, будут сообщаться столкновения.

<a id="entry-25cccb8b6d90e2"></a>

### `exclude_parent`

Тип `bool` · Запись `set_exclude_parent_body` · Чтение `get_exclude_parent_body` · По умолчанию `true`

Если `true`, этот луч не будет сообщать о столкновениях с родительским узлом. Это свойство действует только в том случае, если родительский узел — [CollisionObject3D](type-CollisionObject3D.md). См. также `Node.get_parent` и `add_exception`.

<a id="entry-d426440b0c94fc"></a>

### `hit_back_faces`

Тип `bool` · Запись `set_hit_back_faces` · Чтение `is_hit_back_faces_enabled` · По умолчанию `true`

Если `true`, луч попадет на задние грани с вогнутыми многоугольными формами с включенной задней гранью или на формы карты высот.

<a id="entry-d67631cc104f2e"></a>

### `hit_from_inside`

Тип `bool` · Запись `set_hit_from_inside` · Чтение `is_hit_from_inside_enabled` · По умолчанию `false`

Если `true`, луч обнаружит попадание при запуске внутри фигур. В этом случае нормаль столкновения будет `Vector3(0, 0, 0)`. Не влияет на фигуры без объема, такие как вогнутый многоугольник или карта высот.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector3` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector3(0, -1, 0)`

Точка назначения луча относительно `Node3D.position` этого луча.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[ray_cast_3d.cpp, строка 115](../source/scene/781a698759d0a5.html#f13)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[ray_cast_3d.cpp, строка 135](../source/scene/781a698759d0a5.html#f14)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ac4d043afdf17"></a>

### `set_target_position(local_point: Vector3) → void`

[ray_cast_3d.cpp, строка 40](../source/scene/781a698759d0a5.html#f0)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-637342244e79a7"></a>

### `get_target_position() → Vector3`

[ray_cast_3d.cpp, строка 53](../source/scene/781a698759d0a5.html#f1)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[ray_cast_3d.cpp, строка 57](../source/scene/781a698759d0a5.html#f2)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[ray_cast_3d.cpp, строка 61](../source/scene/781a698759d0a5.html#f3)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075d4bc2382503"></a>

### `set_exclude_parent_body(mask: bool) → void`

[ray_cast_3d.cpp, строка 139](../source/scene/781a698759d0a5.html#f15)

Записывает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72b8230f83d31a"></a>

### `get_exclude_parent_body() → bool`

[ray_cast_3d.cpp, строка 159](../source/scene/781a698759d0a5.html#f16)

Возвращает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[ray_cast_3d.cpp, строка 297](../source/scene/781a698759d0a5.html#f25)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[ray_cast_3d.cpp, строка 301](../source/scene/781a698759d0a5.html#f26)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[ray_cast_3d.cpp, строка 305](../source/scene/781a698759d0a5.html#f27)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[ray_cast_3d.cpp, строка 309](../source/scene/781a698759d0a5.html#f28)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3c62a3a68264"></a>

### `set_hit_from_inside(enable: bool) → void`

[ray_cast_3d.cpp, строка 313](../source/scene/781a698759d0a5.html#f29)

Записывает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aafb6abcbb0de7"></a>

### `is_hit_from_inside_enabled() → bool`

[ray_cast_3d.cpp, строка 317](../source/scene/781a698759d0a5.html#f30)

Возвращает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-26c5778cbf0da7"></a>

### `set_hit_back_faces(enable: bool) → void`

[ray_cast_3d.cpp, строка 321](../source/scene/781a698759d0a5.html#f31)

Записывает значение свойства `hit_back_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0fbfef06933ff6"></a>

### `is_hit_back_faces_enabled() → bool`

[ray_cast_3d.cpp, строка 325](../source/scene/781a698759d0a5.html#f32)

Возвращает значение свойства `hit_back_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7f4a7f0ec65b56"></a>

### `set_debug_shape_custom_color(debug_shape_custom_color: Color) → void`

[ray_cast_3d.cpp, строка 447](../source/scene/781a698759d0a5.html#f39)

Записывает значение свойства `debug_shape_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37ac2f6056fe9a"></a>

### `get_debug_shape_custom_color() → Color`

[ray_cast_3d.cpp, строка 459](../source/scene/781a698759d0a5.html#f41)

Возвращает значение свойства `debug_shape_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6621113b7aa09f"></a>

### `set_debug_shape_thickness(debug_shape_thickness: int) → void`

[ray_cast_3d.cpp, строка 426](../source/scene/781a698759d0a5.html#f36)

Записывает значение свойства `debug_shape_thickness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-377fcec27ef225"></a>

### `get_debug_shape_thickness() → int`

[ray_cast_3d.cpp, строка 397](../source/scene/781a698759d0a5.html#f34)

Возвращает значение свойства `debug_shape_thickness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/ray_cast_3d.cpp](../source/scene/781a698759d0a5.html)
