# PhysicsPointQueryParameters3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsPointQueryParameters3D.xml)

Предоставляет параметры для `PhysicsDirectSpaceState3D.intersect_point`.

Изменяя различные свойства этого объекта, такие как положение точки, вы можете настроить параметры для `PhysicsDirectSpaceState3D.intersect_point`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6d30d4c6bc3179"></a>

### `collide_with_areas`

Тип `bool` · Запись `set_collide_with_areas` · Чтение `is_collide_with_areas_enabled` · По умолчанию `false`

Если `true`, запрос будет учитывать [Area3D](type-Area3D.md).

<a id="entry-cc084435b940bc"></a>

### `collide_with_bodies`

Тип `bool` · Запись `set_collide_with_bodies` · Чтение `is_collide_with_bodies_enabled` · По умолчанию `true`

Если `true`, запрос будет учитывать [PhysicsBody3D](type-PhysicsBody3D.md).

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `4294967295`

Слои физики, которые запрос обнаружит (как битовую маску). По умолчанию обнаруживаются все слои столкновений. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-cd8120ae07b8e3"></a>

### `exclude`

Тип `RID[]` · Запись `set_exclude` · Чтение `get_exclude` · По умолчанию `[]`

Список [RID](type-RID.md) объектов, которые будут исключены из столкновений. Используйте `CollisionObject3D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом, производным от [CollisionObject3D](type-CollisionObject3D.md).
**Примечание:** Возвращаемый массив копируется, и любые изменения в нем не обновят исходное значение свойства. Чтобы обновить значение, вам нужно изменить возвращаемый массив, а затем снова назначить его свойству.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector3` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector3(0, 0, 0)`

Запрашиваемая позиция в глобальных координатах.

## Дополнительные методы в дампе Windows

<a id="entry-f261043263cec6"></a>

### `set_position(position: Vector3) → void`

[physics_server_3d.h, строка 883](../source/servers/3e0ae4d64e9eac.html#f21)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1f26b27eb3e53"></a>

### `get_position() → Vector3`

[physics_server_3d.h, строка 884](../source/servers/3e0ae4d64e9eac.html#f22)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_3d.h, строка 886](../source/servers/3e0ae4d64e9eac.html#f23)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_3d.h, строка 887](../source/servers/3e0ae4d64e9eac.html#f24)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_3d.cpp, строка 251](../source/servers/6bde356ac604ae.html#f13)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_3d.cpp, строка 258](../source/servers/6bde356ac604ae.html#f14)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_3d.h, строка 889](../source/servers/3e0ae4d64e9eac.html#f25)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_3d.h, строка 890](../source/servers/3e0ae4d64e9eac.html#f26)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_3d.h, строка 892](../source/servers/3e0ae4d64e9eac.html#f27)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_3d.h, строка 893](../source/servers/3e0ae4d64e9eac.html#f28)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
