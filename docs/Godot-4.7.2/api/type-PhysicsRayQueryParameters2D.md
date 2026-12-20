# PhysicsRayQueryParameters2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsRayQueryParameters2D.xml)

Предоставляет параметры для `PhysicsDirectSpaceState2D.intersect_ray`.

Изменяя различные свойства этого объекта, такие как положение луча, можно настроить параметры для `PhysicsDirectSpaceState2D.intersect_ray`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-cc2c0e1665aa95"></a>

### `create(from: Vector2, to: Vector2, collision_mask: int = 4294967295, exclude: RID[] = []) → PhysicsRayQueryParameters2D`

[physics_server_2d.cpp, строка 162](../source/servers/4bda34a7f5e967.html#f5)

Модификаторы `static`

Возвращает новый, предварительно настроенный объект [PhysicsRayQueryParameters2D](type-PhysicsRayQueryParameters2D.md). Используйте его для быстрого создания параметров запроса с использованием наиболее распространенных опций.


```
var query = PhysicsRayQueryParameters2D.create(global_position, global_position + Vector2(0, 100))
var collision = get_world_2d().direct_space_state.intersect_ray(query)
```

## Свойства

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

<a id="entry-853df824f2ccce"></a>

### `from`

Тип `Vector2` · Запись `set_from` · Чтение `get_from` · По умолчанию `Vector2(0, 0)`

Начальная точка запрашиваемого луча в глобальных координатах.

<a id="entry-d67631cc104f2e"></a>

### `hit_from_inside`

Тип `bool` · Запись `set_hit_from_inside` · Чтение `is_hit_from_inside_enabled` · По умолчанию `false`

Если `true`, запрос обнаружит попадание при запуске внутри фигур. В этом случае нормаль столкновения будет `Vector2(0, 0)`. Не влияет на вогнутые полигоны фигур.

<a id="entry-9debd583e07ddc"></a>

### `to`

Тип `Vector2` · Запись `set_to` · Чтение `get_to` · По умолчанию `Vector2(0, 0)`

Конечная точка запрашиваемого луча в глобальных координатах.

## Дополнительные методы в дампе Windows

<a id="entry-1ff2e3d008f2f0"></a>

### `set_from(from: Vector2) → void`

[physics_server_2d.h, строка 644](../source/servers/35b74a9e86562b.html#f5)

Записывает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d23652c0c3355c"></a>

### `get_from() → Vector2`

[physics_server_2d.h, строка 645](../source/servers/35b74a9e86562b.html#f6)

Возвращает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e33d4145db702d"></a>

### `set_to(to: Vector2) → void`

[physics_server_2d.h, строка 647](../source/servers/35b74a9e86562b.html#f7)

Записывает значение свойства `to`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02bf4d72505552"></a>

### `get_to() → Vector2`

[physics_server_2d.h, строка 648](../source/servers/35b74a9e86562b.html#f8)

Возвращает значение свойства `to`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_2d.h, строка 650](../source/servers/35b74a9e86562b.html#f9)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_2d.h, строка 651](../source/servers/35b74a9e86562b.html#f10)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_2d.cpp, строка 172](../source/servers/4bda34a7f5e967.html#f6)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_2d.cpp, строка 179](../source/servers/4bda34a7f5e967.html#f7)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_2d.h, строка 653](../source/servers/35b74a9e86562b.html#f11)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_2d.h, строка 654](../source/servers/35b74a9e86562b.html#f12)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_2d.h, строка 656](../source/servers/35b74a9e86562b.html#f13)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_2d.h, строка 657](../source/servers/35b74a9e86562b.html#f14)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3c62a3a68264"></a>

### `set_hit_from_inside(enable: bool) → void`

[physics_server_2d.h, строка 659](../source/servers/35b74a9e86562b.html#f15)

Записывает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aafb6abcbb0de7"></a>

### `is_hit_from_inside_enabled() → bool`

[physics_server_2d.h, строка 660](../source/servers/35b74a9e86562b.html#f16)

Возвращает значение свойства `hit_from_inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
