# PhysicsShapeQueryParameters2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsShapeQueryParameters2D.xml)

Предоставляет параметры для методов [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md).

Изменяя различные свойства этого объекта, такие как форма, вы можете настраивать параметры методов [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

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

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.0`

Граница столкновения для формы.

<a id="entry-31ab8ce48ba228"></a>

### `motion`

Тип `Vector2` · Запись `set_motion` · Чтение `get_motion` · По умолчанию `Vector2(0, 0)`

Движение запрашиваемой формы.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Resource` · Запись `set_shape` · Чтение `get_shape`

[Shape2D](type-Shape2D.md), который будет использоваться для запросов на столкновение/пересечение. Он хранит фактическую ссылку, которая позволяет избежать освобождения формы при использовании для запросов, поэтому всегда предпочитайте использовать его вместо `shape_rid`.

<a id="entry-791bd61161e307"></a>

### `shape_rid`

Тип `RID` · Запись `set_shape_rid` · Чтение `get_shape_rid` · По умолчанию `RID()`

[RID](type-RID.md) запрошенной формы, которая будет использоваться для запросов на столкновение/пересечение. Используйте это вместо `shape`, если вы хотите оптимизировать производительность с помощью API серверов:



```gdscript
var shape_rid = PhysicsServer2D.circle_shape_create()
var radius = 64
PhysicsServer2D.shape_set_data(shape_rid, radius)

var params = PhysicsShapeQueryParameters2D.new()
params.shape_rid = shape_rid

# Выполняйте физические запросы здесь...

# Освободите форму после завершения физических запросов.
PhysicsServer2D.free_rid(shape_rid)
```




```csharp
RID shapeRid = PhysicsServer2D.CircleShapeCreate();
int radius = 64;
PhysicsServer2D.ShapeSetData(shapeRid, radius);

var params = new PhysicsShapeQueryParameters2D();
params.ShapeRid = shapeRid;

// Выполняйте физические запросы здесь...

// Освободите форму после завершения физических запросов.
PhysicsServer2D.FreeRid(shapeRid);
```

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform2D(1, 0, 0, 1, 0, 0)`

Матрица преобразования запрашиваемой формы.

## Дополнительные методы в дампе Windows

<a id="entry-7f75cec662df20"></a>

### `set_shape(shape: Resource) → void`

[physics_server_2d.cpp, строка 270](../source/servers/4bda34a7f5e967.html#f12)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca16dbf45d08e4"></a>

### `get_shape() → Resource`

[physics_server_2d.h, строка 710](../source/servers/35b74a9e86562b.html#f29)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aec2ae9a62d7c1"></a>

### `set_shape_rid(shape: RID) → void`

[physics_server_2d.cpp, строка 276](../source/servers/4bda34a7f5e967.html#f13)

Записывает значение свойства `shape_rid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-763faad7c4dfe7"></a>

### `get_shape_rid() → RID`

[physics_server_2d.h, строка 713](../source/servers/35b74a9e86562b.html#f30)

Возвращает значение свойства `shape_rid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e0dc5b66f7a33"></a>

### `set_transform(transform: Transform2D) → void`

[physics_server_2d.h, строка 715](../source/servers/35b74a9e86562b.html#f31)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1b2dd2bc00641"></a>

### `get_transform() → Transform2D`

[physics_server_2d.h, строка 716](../source/servers/35b74a9e86562b.html#f32)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c9e42d65d04bc"></a>

### `set_motion(motion: Vector2) → void`

[physics_server_2d.h, строка 718](../source/servers/35b74a9e86562b.html#f33)

Записывает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-175f5729dad75d"></a>

### `get_motion() → Vector2`

[physics_server_2d.h, строка 719](../source/servers/35b74a9e86562b.html#f34)

Возвращает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[physics_server_2d.h, строка 721](../source/servers/35b74a9e86562b.html#f35)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[physics_server_2d.h, строка 722](../source/servers/35b74a9e86562b.html#f36)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_2d.h, строка 724](../source/servers/35b74a9e86562b.html#f37)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_2d.h, строка 725](../source/servers/35b74a9e86562b.html#f38)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_2d.cpp, строка 283](../source/servers/4bda34a7f5e967.html#f14)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_2d.cpp, строка 290](../source/servers/4bda34a7f5e967.html#f15)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_2d.h, строка 727](../source/servers/35b74a9e86562b.html#f39)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_2d.h, строка 728](../source/servers/35b74a9e86562b.html#f40)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_2d.h, строка 730](../source/servers/35b74a9e86562b.html#f41)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_2d.h, строка 731](../source/servers/35b74a9e86562b.html#f42)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
