# ShapeCast3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ShapeCast3D.xml)

Трехмерная фигура, охватывающая область пространства для обнаружения [CollisionObject3D](type-CollisionObject3D.md)-ов.

Приведение формы позволяет обнаруживать объекты столкновения, перемещая его `shape` вдоль направления приведения, определяемого `target_position`. Это похоже на [RayCast3D](type-RayCast3D.md), но позволяет перемещать область пространства, а не просто прямую линию. [ShapeCast3D](type-ShapeCast3D.md) может обнаруживать несколько объектов столкновения. Это полезно для таких вещей, как широкие лазерные лучи или привязка простой формы к полу.
Немедленное перекрытие столкновений можно выполнить, установив `target_position` на `Vector3(0, 0, 0)` и вызвав `force_shapecast_update` в том же физическом кадре. Это помогает преодолеть некоторые ограничения [Area3D](type-Area3D.md) при использовании в качестве мгновенной области обнаружения, поскольку информация о столкновении не сразу доступна ему.
**Примечание:** Приведение формы требует больших вычислительных затрат, чем приведение лучей.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8e84a84a2961b6"></a>

### `add_exception(node: CollisionObject3D) → void`

[shape_cast_3d.cpp, строка 449](../source/scene/deca960bcf8562.html#f33)

Добавляет исключение столкновений, чтобы фигура не сообщала о столкновениях с указанным узлом.

<a id="entry-fc55daf01695d7"></a>

### `add_exception_rid(rid: RID) → void`

[shape_cast_3d.cpp, строка 445](../source/scene/deca960bcf8562.html#f32)

Добавляет исключение столкновений, чтобы фигура не сообщала о столкновениях с указанным [RID](type-RID.md).

<a id="entry-56cb109967d557"></a>

### `clear_exceptions() → void`

[shape_cast_3d.cpp, строка 463](../source/scene/deca960bcf8562.html#f36)

Удаляет все исключения столкновений для этой фигуры.

<a id="entry-752b93e9a6d48b"></a>

### `force_shapecast_update() → void`

[shape_cast_3d.cpp, строка 441](../source/scene/deca960bcf8562.html#f31)

Обновляет информацию о столкновении для фигуры немедленно, не дожидаясь следующего вызова `_physics_process`. Используйте этот метод, например, когда фигура или ее родительский элемент изменили состояние.
**Примечание:** Установка `enabled` на `true` не требуется для работы этого.

<a id="entry-25cf02a9094fbc"></a>

### `get_closest_collision_safe_fraction() → float`

[shape_cast_3d.cpp, строка 322](../source/scene/deca960bcf8562.html#f22)

Модификаторы `const`

Возвращает долю от начала этого приведения до его `target_position` того, насколько далеко может переместиться фигура, не вызывая столкновения, в виде значения между `0.0` и `1.0`.

<a id="entry-86bb180dd71c92"></a>

### `get_closest_collision_unsafe_fraction() → float`

[shape_cast_3d.cpp, строка 326](../source/scene/deca960bcf8562.html#f23)

Модификаторы `const`

Возвращает долю от начала этого приведения до его `target_position` того, как далеко должна переместиться фигура, чтобы вызвать столкновение, как значение между `0.0` и `1.0`.
В идеальных условиях это было бы то же самое, что и `get_closest_collision_safe_fraction`, однако приведение фигуры вычисляется дискретными шагами, поэтому точная точка столкновения может находиться между двумя вычисленными позициями.

<a id="entry-b8abea24e475fc"></a>

### `get_collider(index: int) → Object`

[shape_cast_3d.cpp, строка 293](../source/scene/deca960bcf8562.html#f17)

Модификаторы `const`

Возвращает столкнувшийся [Object](type-Object.md) одного из нескольких столкновений в `index` или `null`, если ни один объект не пересекает фигуру (т. е. `is_colliding` возвращает `false`).

<a id="entry-5a0f34f1fbe36a"></a>

### `get_collider_rid(index: int) → RID`

[shape_cast_3d.cpp, строка 302](../source/scene/deca960bcf8562.html#f18)

Модификаторы `const`

Возвращает [RID](type-RID.md) столкнувшегося объекта одного из нескольких столкновений в `index`.

<a id="entry-b04a3dc58a0656"></a>

### `get_collider_shape(index: int) → int`

[shape_cast_3d.cpp, строка 307](../source/scene/deca960bcf8562.html#f19)

Модификаторы `const`

Возвращает идентификатор сталкивающейся фигуры одного из нескольких столкновений в `index` или `0`, если ни один объект не пересекает фигуру (т.е. `is_colliding` возвращает `false`).

<a id="entry-d0c92939ae1c88"></a>

### `get_collision_count() → int`

[shape_cast_3d.cpp, строка 285](../source/scene/deca960bcf8562.html#f15)

Модификаторы `const`

Количество столкновений, обнаруженных в точке удара. Используйте это для итерации по нескольким столкновениям, как предусмотрено методами `get_collider`, `get_collider_shape`, `get_collision_point` и `get_collision_normal`.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[shape_cast_3d.cpp, строка 279](../source/scene/deca960bcf8562.html#f14)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-91142ca9dae500"></a>

### `get_collision_normal(index: int) → Vector3`

[shape_cast_3d.cpp, строка 317](../source/scene/deca960bcf8562.html#f21)

Модификаторы `const`

Возвращает нормаль одного из нескольких столкновений в точке `index` пересекающегося объекта.

<a id="entry-539b32ed6ba621"></a>

### `get_collision_point(index: int) → Vector3`

[shape_cast_3d.cpp, строка 312](../source/scene/deca960bcf8562.html#f20)

Модификаторы `const`

Возвращает точку столкновения одного из нескольких столкновений в `index`, где фигура пересекает сталкивающийся объект.
**Примечание:** Эта точка находится в **глобальной** системе координат.

<a id="entry-639fcd9f98c501"></a>

### `is_colliding() → bool`

[shape_cast_3d.cpp, строка 289](../source/scene/deca960bcf8562.html#f16)

Модификаторы `const`

Возвращает, пересекается ли какой-либо объект с вектором фигуры (с учетом длины вектора).

<a id="entry-d6859e58214420"></a>

### `remove_exception(node: CollisionObject3D) → void`

[shape_cast_3d.cpp, строка 458](../source/scene/deca960bcf8562.html#f35)

Удаляет исключение столкновения, чтобы фигура не сообщала о столкновениях с указанным узлом.

<a id="entry-875ba20e776de2"></a>

### `remove_exception_rid(rid: RID) → void`

[shape_cast_3d.cpp, строка 454](../source/scene/deca960bcf8562.html#f34)

Удаляет исключение столкновения, чтобы фигура не сообщала о столкновениях с указанным [RID](type-RID.md).

<a id="entry-cf11d386857320"></a>

### `resource_changed(resource: Resource) → void`

[shape_cast_3d.cpp, строка 331](../source/scene/deca960bcf8562.html#f24)

Этот метод ничего не даёт.

**deprecated** Вместо этого используйте `Resource.changed`.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[shape_cast_3d.cpp, строка 267](../source/scene/deca960bcf8562.html#f13)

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

Маска столкновения формы. Будут обнаружены только те объекты, находящиеся хотя бы в одном из слое столкновения, включенном в маске. Для получения дополнительной информации см. [Слои и маски столкновения](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-cf899f5ac08ecf"></a>

### `collision_result`

Тип `Array` · Чтение `get_collision_result` · По умолчанию `[]`

Возвращает полную информацию о столкновении из столкновительного развертки. Возвращаемые данные такие же, как в методе `PhysicsDirectSpaceState3D.get_rest_info`.

<a id="entry-68b858c29c8653"></a>

### `debug_shape_custom_color`

Тип `Color` · Запись `set_debug_shape_custom_color` · Чтение `get_debug_shape_custom_color` · По умолчанию `Color(0, 0, 0, 1)`

Пользовательский цвет для рисования фигуры в редакторе и во время выполнения, если **Видимые формы столкновения** включены в меню **Отладка**. Этот цвет будет выделен во время выполнения, если [ShapeCast3D](type-ShapeCast3D.md) сталкивается с чем-то.
Если установлено значение `Цвет(0.0, 0.0, 0.0)` (по умолчанию), используется цвет, заданный в `ProjectSettings.debug/shapes/collision/shape_color`.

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

Тип `Shape3D` · Запись `set_shape` · Чтение `get_shape`

Форма, которая будет использоваться для запросов на столкновение.

<a id="entry-3ad54a2658c234"></a>

### `target_position`

Тип `Vector3` · Запись `set_target_position` · Чтение `get_target_position` · По умолчанию `Vector3(0, -1, 0)`

Точка назначения фигуры относительно `Node3D.position` этого узла.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[shape_cast_3d.cpp, строка 199](../source/scene/deca960bcf8562.html#f3)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[shape_cast_3d.cpp, строка 219](../source/scene/deca960bcf8562.html#f4)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f1028c14c0e684"></a>

### `set_shape(shape: Shape3D) → void`

[shape_cast_3d.cpp, строка 343](../source/scene/deca960bcf8562.html#f26)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49af4a9f5d2411"></a>

### `get_shape() → Shape3D`

[shape_cast_3d.cpp, строка 364](../source/scene/deca960bcf8562.html#f27)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ac4d043afdf17"></a>

### `set_target_position(local_point: Vector3) → void`

[shape_cast_3d.cpp, строка 223](../source/scene/deca960bcf8562.html#f5)

Записывает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-637342244e79a7"></a>

### `get_target_position() → Vector3`

[shape_cast_3d.cpp, строка 239](../source/scene/deca960bcf8562.html#f6)

Возвращает значение свойства `target_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[shape_cast_3d.cpp, строка 243](../source/scene/deca960bcf8562.html#f7)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[shape_cast_3d.cpp, строка 247](../source/scene/deca960bcf8562.html#f8)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b35ab28104713f"></a>

### `set_max_results(max_results: int) → void`

[shape_cast_3d.cpp, строка 251](../source/scene/deca960bcf8562.html#f9)

Записывает значение свойства `max_results`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2f9b5321da659"></a>

### `get_max_results() → int`

[shape_cast_3d.cpp, строка 255](../source/scene/deca960bcf8562.html#f10)

Возвращает значение свойства `max_results`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[shape_cast_3d.cpp, строка 259](../source/scene/deca960bcf8562.html#f11)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[shape_cast_3d.cpp, строка 263](../source/scene/deca960bcf8562.html#f12)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075d4bc2382503"></a>

### `set_exclude_parent_body(mask: bool) → void`

[shape_cast_3d.cpp, строка 368](../source/scene/deca960bcf8562.html#f28)

Записывает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-72b8230f83d31a"></a>

### `get_exclude_parent_body() → bool`

[shape_cast_3d.cpp, строка 386](../source/scene/deca960bcf8562.html#f29)

Возвращает значение свойства `exclude_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[shape_cast_3d.cpp, строка 467](../source/scene/deca960bcf8562.html#f37)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[shape_cast_3d.cpp, строка 471](../source/scene/deca960bcf8562.html#f38)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[shape_cast_3d.cpp, строка 475](../source/scene/deca960bcf8562.html#f39)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[shape_cast_3d.cpp, строка 479](../source/scene/deca960bcf8562.html#f40)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0aed4bcc2bac1"></a>

### `get_collision_result() → Array`

[shape_cast_3d.cpp, строка 483](../source/scene/deca960bcf8562.html#f41)

Возвращает значение свойства `collision_result`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7f4a7f0ec65b56"></a>

### `set_debug_shape_custom_color(debug_shape_custom_color: Color) → void`

[shape_cast_3d.cpp, строка 530](../source/scene/deca960bcf8562.html#f45)

Записывает значение свойства `debug_shape_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37ac2f6056fe9a"></a>

### `get_debug_shape_custom_color() → Color`

[shape_cast_3d.cpp, строка 542](../source/scene/deca960bcf8562.html#f47)

Возвращает значение свойства `debug_shape_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/shape_cast_3d.cpp](../source/scene/deca960bcf8562.html)
