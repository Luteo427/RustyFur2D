# PhysicsRayQueryParameters3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsRayQueryParameters3D.xml)

Предоставляет параметры для `PhysicsDirectSpaceState3D.intersect_ray`.

Изменяя различные свойства этого объекта, такие как положение луча, можно настроить параметры для `PhysicsDirectSpaceState3D.intersect_ray`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4a2c881a6027ac"></a>

### `create(from: Vector3, to: Vector3, collision_mask: int = 4294967295, exclude: RID[] = []) → PhysicsRayQueryParameters3D`

[physics_server_3d.cpp, строка 241](../source/servers/6bde356ac604ae.html#f12)

Модификаторы `static`

Возвращает новый, предварительно настроенный объект [PhysicsRayQueryParameters3D](type-PhysicsRayQueryParameters3D.md). Используйте его для быстрого создания параметров запроса с использованием наиболее распространенных опций.


```
var query = PhysicsRayQueryParameters3D.create(position, position + Vector3(0, -10, 0))
var collision = get_world_3d().direct_space_state.intersect_ray(query)
```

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

<a id="entry-853df824f2ccce"></a>

### `from`

Тип `Vector3` · Запись `set_from` · Чтение `get_from` · По умолчанию `Vector3(0, 0, 0)`

Начальная точка запрашиваемого луча в глобальных координатах.

<a id="entry-d426440b0c94fc"></a>

### `hit_back_faces`

Тип `bool` · Запись `set_hit_back_faces` · Чтение `is_hit_back_faces_enabled` · По умолчанию `true`

Если `true`, запрос будет попадать на задние грани с вогнутыми многоугольными формами с включенной задней гранью или формами карты высот.

<a id="entry-d67631cc104f2e"></a>

### `hit_from_inside`

Тип `bool` · Запись `set_hit_from_inside` · Чтение `is_hit_from_inside_enabled` · По умолчанию `false`

Если `true`, запрос обнаружит попадание при запуске внутри фигур. В этом случае нормаль столкновения будет `Vector3(0, 0, 0)`. Не влияет на вогнутые многоугольные фигуры или фигуры карты высот.

<a id="entry-9debd583e07ddc"></a>

### `to`

Тип `Vector3` · Запись `set_to` · Чтение `get_to` · По умолчанию `Vector3(0, 0, 0)`

Конечная точка запрашиваемого луча в глобальных координатах.

## Дополнительные методы в дампе Windows

<a id="entry-0ef2e210ec3711"></a>

### `set_from(from: Vector3) → void`

[physics_server_3d.h, строка 847](../source/servers/3e0ae4d64e9eac.html#f6)

Записывает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-05e7799caad9f1"></a>

### `get_from() → Vector3`

[physics_server_3d.h, строка 848](../source/servers/3e0ae4d64e9eac.html#f7)

Возвращает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-305ddc7f9558d4"></a>

### `set_to(to: Vector3) → void`

[physics_server_3d.h, строка 850](../source/servers/3e0ae4d64e9eac.html#f8)

Записывает значение свойства `to`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b31d1a0deff929"></a>

### `get_to() → Vector3`

[physics_server_3d.h, строка 851](../source/servers/3e0ae4d64e9eac.html#f9)

Возвращает значение свойства `to`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_3d.h, строка 853](../source/servers/3e0ae4d64e9eac.html#f10)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_3d.h, строка 854](../source/servers/3e0ae4d64e9eac.html#f11)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_3d.cpp, строка 185](../source/servers/6bde356ac604ae.html#f9)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_3d.cpp, строка 192](../source/servers/6bde356ac604ae.html#f10)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_3d.h, строка 856](../source/servers/3e0ae4d64e9eac.html#f12)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_3d.h, строка 857](../source/servers/3e0ae4d64e9eac.html#f13)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_3d.h, строка 859](../source/servers/3e0ae4d64e9eac.html#f14)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_3d.h, строка 860](../source/servers/3e0ae4d64e9eac.html#f15)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3c62a3a68264"></a>

### `set_hit_from_inside(enable: bool) → void`

[physics_server_3d.h, строка 862](../source/servers/3e0ae4d64e9eac.html#f16)

Записывает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aafb6abcbb0de7"></a>

### `is_hit_from_inside_enabled() → bool`

[physics_server_3d.h, строка 863](../source/servers/3e0ae4d64e9eac.html#f17)

Возвращает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-26c5778cbf0da7"></a>

### `set_hit_back_faces(enable: bool) → void`

[physics_server_3d.h, строка 865](../source/servers/3e0ae4d64e9eac.html#f18)

Записывает значение свойства `hit_back_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0fbfef06933ff6"></a>

### `is_hit_back_faces_enabled() → bool`

[physics_server_3d.h, строка 866](../source/servers/3e0ae4d64e9eac.html#f19)

Возвращает значение свойства `hit_back_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
