# ShapeCast2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShapeCast2D.xml)

Двумерная фигура, которая прочесывает область пространства для обнаружения [CollisionObject2D](type-CollisionObject2D.md).

Приведение формы позволяет обнаруживать объекты столкновения, перемещая его `shape` вдоль направления приведения, определяемого `target_position`. Это похоже на [RayCast2D](type-RayCast2D.md), но позволяет перемещать область пространства, а не просто прямую линию. [ShapeCast2D](type-ShapeCast2D.md) может обнаруживать несколько объектов столкновения. Это полезно для таких вещей, как широкие лазерные лучи или привязка простой формы к полу.
Немедленное перекрытие столкновений можно выполнить, установив `target_position` на `Vector2(0, 0)` и вызвав `force_shapecast_update` в том же физическом кадре. Это помогает преодолеть некоторые ограничения [Area2D](type-Area2D.md) при использовании в качестве мгновенной области обнаружения, поскольку информация о столкновении не сразу доступна ему.
**Примечание:** Приведение формы требует больших вычислительных затрат, чем приведение лучей.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-e265319a2684c1"></a>

### `add_exception(node: CollisionObject2D) → void`

[shape_cast_2d.cpp, строка 353](../source/scene/046c1580f22422.html#f30)

Добавляет исключение столкновений, чтобы фигура не сообщала о столкновениях с указанным узлом.

<a id="entry-fc55daf01695d7"></a>

### `add_exception_rid(rid: RID) → void`

[shape_cast_2d.cpp, строка 349](../source/scene/046c1580f22422.html#f29)

Добавляет исключение столкновений, чтобы фигура не сообщала о столкновениях с указанным [RID](type-RID.md).

<a id="entry-56cb109967d557"></a>

### `clear_exceptions() → void`

[shape_cast_2d.cpp, строка 367](../source/scene/046c1580f22422.html#f33)

Удаляет все исключения столкновений для этой фигуры.

<a id="entry-752b93e9a6d48b"></a>

### `force_shapecast_update() → void`

[shape_cast_2d.cpp, строка 345](../source/scene/046c1580f22422.html#f28)

Обновляет информацию о столкновении для фигуры немедленно, не дожидаясь следующего вызова `_physics_process`. Используйте этот метод, например, когда фигура или ее родительский элемент изменили состояние.
**Примечание:** Установка `enabled` на `true` не требуется для работы этого.

<a id="entry-25cf02a9094fbc"></a>

### `get_closest_collision_safe_fraction() → float`

[shape_cast_2d.cpp, строка 131](../source/scene/046c1580f22422.html#f17)

Модификаторы `const`

Возвращает долю от начала этого приведения до его `target_position` того, насколько далеко может переместиться фигура, не вызывая столкновения, в виде значения между `0.0` и `1.0`.

<a id="entry-86bb180dd71c92"></a>

### `get_closest_collision_unsafe_fraction() → float`

[shape_cast_2d.cpp, строка 135](../source/scene/046c1580f22422.html#f18)

Модификаторы `const`

Возвращает долю от начала этого приведения до его `target_position` того, как далеко должна переместиться фигура, чтобы вызвать столкновение, как значение между `0.0` и `1.0`.
В идеальных условиях это было бы то же самое, что и `get_closest_collision_safe_fraction`, однако приведение фигуры вычисляется дискретными шагами, поэтому точная точка столкновения может находиться между двумя вычисленными позициями.

<a id="entry-b8abea24e475fc"></a>

### `get_collider(index: int) → Object`

[shape_cast_2d.cpp, строка 102](../source/scene/046c1580f22422.html#f12)

Модификаторы `const`

Возвращает столкнувшийся [Object](type-Object.md) одного из нескольких столкновений в `index` или `null`, если ни один объект не пересекает фигуру (т. е. `is_colliding` возвращает `false`).

<a id="entry-5a0f34f1fbe36a"></a>

### `get_collider_rid(index: int) → RID`

[shape_cast_2d.cpp, строка 111](../source/scene/046c1580f22422.html#f13)

Модификаторы `const`

Возвращает [RID](type-RID.md) столкнувшегося объекта одного из нескольких столкновений в `index`.

<a id="entry-b04a3dc58a0656"></a>

### `get_collider_shape(index: int) → int`

[shape_cast_2d.cpp, строка 116](../source/scene/046c1580f22422.html#f14)

Модификаторы `const`

Возвращает идентификатор сталкивающейся фигуры одного из нескольких столкновений в `index` или `0`, если ни один объект не пересекает фигуру (т.е. `is_colliding` возвращает `false`).

<a id="entry-d0c92939ae1c88"></a>

### `get_collision_count() → int`

[shape_cast_2d.cpp, строка 94](../source/scene/046c1580f22422.html#f10)

Модификаторы `const`

Количество столкновений, обнаруженных в точке удара. Используйте это для итерации по нескольким столкновениям, как предусмотрено методами `get_collider`, `get_collider_shape`, `get_collision_point` и `get_collision_normal`.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[shape_cast_2d.cpp, строка 88](../source/scene/046c1580f22422.html#f9)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-f53e0b4f397413"></a>

### `get_collision_normal(index: int) → Vector2`

[shape_cast_2d.cpp, строка 126](../source/scene/046c1580f22422.html#f16)

Модификаторы `const`

Возвращает нормаль одного из нескольких столкновений в точке `index` пересекающегося объекта.

<a id="entry-c48b500c232045"></a>

### `get_collision_point(index: int) → Vector2`

[shape_cast_2d.cpp, строка 121](../source/scene/046c1580f22422.html#f15)

Модификаторы `const`

Возвращает точку столкновения одного из нескольких столкновений в `index`, где фигура пересекает сталкивающийся объект.
**Примечание:** Эта точка находится в **глобальной** системе координат.

<a id="entry-639fcd9f98c501"></a>

### `is_colliding() → bool`

[shape_cast_2d.cpp, строка 98](../source/scene/046c1580f22422.html#f11)

Модификаторы `const`

Возвращает, пересекается ли какой-либо объект с вектором фигуры (с учетом длины вектора).

<a id="entry-09a9ecb699341f"></a>

### `remove_exception(node: CollisionObject2D) → void`

[shape_cast_2d.cpp, строка 362](../source/scene/046c1580f22422.html#f32)

Удаляет исключение столкновения, чтобы фигура не сообщала о столкновениях с указанным узлом.

<a id="entry-875ba20e776de2"></a>

### `remove_exception_rid(rid: RID) → void`

[shape_cast_2d.cpp, строка 358](../source/scene/046c1580f22422.html#f31)

Удаляет исключение столкновения, чтобы фигура не сообщала о столкновениях с указанным [RID](type-RID.md).

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[shape_cast_2d.cpp, строка 76](../source/scene/046c1580f22422.html#f8)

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

Маска столкновения формы. Будут обнаружены только те объекты, находящиеся хотя бы в одном из слое столкновения, включенном в маске. Для получения дополнительной информации см. [Слои и маски столкновения](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-cf899f5ac08ecf"></a>

### `collision_result`

Тип `Array` · Чтение `get_collision_result` · По умолчанию `[]`

Возвращает полную информацию о столкновениях из столкновительного развертки. Возвращаемые данные такие же, как в методе `PhysicsDirectSpaceState2D.get_rest_info`.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `true`, будут сообщаться столкновения.

<a id="entry-25cccb8b6d90e2"></a>

### `exclude_parent`

Тип `bool` · Запись `set_exclude_parent_body` · Чтение `get_exclude_parent_body` · По умолчанию `true`

Если `true`, родительский узел будет исключен из обнаружения столкновений.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.0`

Запас на столкновение для формы. Больший запас помогает обнаруживать столкновения более последовательно, за счет точности.

<a id="entry-5f4651a578fcd4"></a>

### `max_results`

Тип `int` · Запись `set_max_results` · Чтение `get_max_results` · По умолчанию `32`

С помощью этого параметра можно ограничить количество пересечений, чтобы сократить время обработки.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Shape2D` · Запись `set_shape` · Чтение `get_shape`

Форма, которая будет использоваться для запросов на столкновение.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector2` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector2(0, 50)`

Точка назначения фигуры относительно `Node2D.position` этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[shape_cast_2d.cpp, строка 139](../source/scene/046c1580f22422.html#f19)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[shape_cast_2d.cpp, строка 150](../source/scene/046c1580f22422.html#f20)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33712281084eb5"></a>

### `set_shape(shape: Shape2D) → void`

[shape_cast_2d.cpp, строка 154](../source/scene/046c1580f22422.html#f21)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8204a943bb76f"></a>

### `get_shape() → Shape2D`

[shape_cast_2d.cpp, строка 171](../source/scene/046c1580f22422.html#f22)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-714e8b81e331dc"></a>

### `set_target_position(local_point: Vector2) → void`

[shape_cast_2d.cpp, строка 41](../source/scene/046c1580f22422.html#f0)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9aa881a9d5e77"></a>

### `get_target_position() → Vector2`

[shape_cast_2d.cpp, строка 48](../source/scene/046c1580f22422.html#f1)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[shape_cast_2d.cpp, строка 52](../source/scene/046c1580f22422.html#f2)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[shape_cast_2d.cpp, строка 56](../source/scene/046c1580f22422.html#f3)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b35ab28104713f"></a>

### `set_max_results(max_results: int) → void`

[shape_cast_2d.cpp, строка 60](../source/scene/046c1580f22422.html#f4)

Записывает значение свойства `max_results`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2f9b5321da659"></a>

### `get_max_results() → int`

[shape_cast_2d.cpp, строка 64](../source/scene/046c1580f22422.html#f5)

Возвращает значение свойства `max_results`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[shape_cast_2d.cpp, строка 68](../source/scene/046c1580f22422.html#f6)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[shape_cast_2d.cpp, строка 72](../source/scene/046c1580f22422.html#f7)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075d4bc2382503"></a>

### `set_exclude_parent_body(mask: bool) → void`

[shape_cast_2d.cpp, строка 175](../source/scene/046c1580f22422.html#f23)

Записывает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72b8230f83d31a"></a>

### `get_exclude_parent_body() → bool`

[shape_cast_2d.cpp, строка 193](../source/scene/046c1580f22422.html#f24)

Возвращает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[shape_cast_2d.cpp, строка 371](../source/scene/046c1580f22422.html#f34)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[shape_cast_2d.cpp, строка 375](../source/scene/046c1580f22422.html#f35)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[shape_cast_2d.cpp, строка 379](../source/scene/046c1580f22422.html#f36)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[shape_cast_2d.cpp, строка 383](../source/scene/046c1580f22422.html#f37)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0aed4bcc2bac1"></a>

### `get_collision_result() → Array`

[shape_cast_2d.cpp, строка 387](../source/scene/046c1580f22422.html#f38)

Возвращает значение свойства `collision_result`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/shape_cast_2d.cpp](../source/scene/046c1580f22422.html)
