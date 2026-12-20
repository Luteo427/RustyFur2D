# PhysicsPointQueryParameters2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsPointQueryParameters2D.xml)

Предоставляет параметры для `PhysicsDirectSpaceState2D.intersect_point`.

Изменяя различные свойства этого объекта, такие как положение точки, вы можете настроить параметры для `PhysicsDirectSpaceState2D.intersect_point`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-bf4582e28c18c9"></a>

### `canvas_instance_id`

Тип `int` · Запись `set_canvas_instance_id` · Чтение `get_canvas_instance_id` · По умолчанию `0`

Если отличается от `0`, ограничивает запрос определенным слоем холста, указанным его идентификатором экземпляра. См. `Object.get_instance_id`.
Если `0`, ограничивает запрос слоем холста по умолчанию Viewport.

<a id="entry-6d30d4c6bc3179"></a>

### `collide_with_areas`

Тип `bool` · Запись `set_collide_with_areas` · Чтение `is_collide_with_areas_enabled` · По умолчанию `false`

Если `true`, запрос будет учитывать [Area2D](type-Area2D.md).

<a id="entry-cc084435b940bc"></a>

### `collide_with_bodies`

Тип `bool` · Запись `set_collide_with_bodies` · Чтение `is_collide_with_bodies_enabled` · По умолчанию `true`

Если `true`, запрос будет учитывать [PhysicsBody2D](type-PhysicsBody2D.md).

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `4294967295`

Слои физики, которые запрос обнаружит (как битовую маску). По умолчанию обнаруживаются все слои столкновений. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-cd8120ae07b8e3"></a>

### `exclude`

Тип `RID[]` · Запись `set_exclude` · Чтение `get_exclude` · По умолчанию `[]`

Список [RID](type-RID.md) объектов, которые будут исключены из столкновений. Используйте `CollisionObject2D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом, производным от [CollisionObject2D](type-CollisionObject2D.md).
**Примечание:** Возвращаемый массив копируется, и любые изменения в нем не обновят исходное значение свойства. Чтобы обновить значение, вам нужно изменить возвращаемый массив, а затем снова назначить его свойству.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Запрашиваемая позиция в глобальных координатах.

## Дополнительные методы в дампе Windows

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[physics_server_2d.h, строка 677](../source/servers/35b74a9e86562b.html#f18)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[physics_server_2d.h, строка 678](../source/servers/35b74a9e86562b.html#f19)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-afcd12089f0d2c"></a>

### `set_canvas_instance_id(canvas_instance_id: int) → void`

[physics_server_2d.h, строка 680](../source/servers/35b74a9e86562b.html#f20)

Записывает значение свойства `canvas_instance_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bdaa5c2332efb8"></a>

### `get_canvas_instance_id() → int`

[physics_server_2d.h, строка 681](../source/servers/35b74a9e86562b.html#f21)

Возвращает значение свойства `canvas_instance_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_2d.h, строка 683](../source/servers/35b74a9e86562b.html#f22)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_2d.h, строка 684](../source/servers/35b74a9e86562b.html#f23)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_2d.cpp, строка 224](../source/servers/4bda34a7f5e967.html#f9)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_2d.cpp, строка 231](../source/servers/4bda34a7f5e967.html#f10)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_2d.h, строка 686](../source/servers/35b74a9e86562b.html#f24)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_2d.h, строка 687](../source/servers/35b74a9e86562b.html#f25)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_2d.h, строка 689](../source/servers/35b74a9e86562b.html#f26)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_2d.h, строка 690](../source/servers/35b74a9e86562b.html#f27)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
