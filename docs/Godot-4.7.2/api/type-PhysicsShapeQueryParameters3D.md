# PhysicsShapeQueryParameters3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsShapeQueryParameters3D.xml)

Предоставляет параметры для методов [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md).

Изменяя различные свойства этого объекта, такие как форма, вы можете настраивать параметры методов [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md).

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

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.0`

Граница столкновения для формы.

<a id="entry-31ab8ce48ba228"></a>

### `motion`

Тип `Vector3` · Запись `set_motion` · Чтение `get_motion` · По умолчанию `Vector3(0, 0, 0)`

Движение запрашиваемой формы.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Resource` · Запись `set_shape` · Чтение `get_shape`

[Shape3D](type-Shape3D.md), который будет использоваться для запросов на столкновение/пересечение. Он хранит фактическую ссылку, которая позволяет избежать освобождения формы при использовании для запросов, поэтому всегда предпочитайте использовать его вместо `shape_rid`.

<a id="entry-791bd61161e307"></a>

### `shape_rid`

Тип `RID` · Запись `set_shape_rid` · Чтение `get_shape_rid` · По умолчанию `RID()`

Идентификатор [RID](type-RID.md) запрашиваемой фигуры, который будет использоваться для запросов на столкновения/пересечения. Используйте его вместо `shape`, если хотите оптимизировать производительность с помощью API серверов:



```gdscript
var shape_rid = PhysicsServer3D.sphere_shape_create()
var radius = 2.0
PhysicsServer3D.shape_set_data(shape_rid, radius)

var params = PhysicsShapeQueryParameters3D.new()
params.shape_rid = shape_rid

# Выполняйте физические запросы здесь...

# После завершения выполнения физических запросов освободите форму.
PhysicsServer3D.free_rid(shape_rid)
```




```csharp
RID shapeRid = PhysicsServer3D.SphereShapeCreate();
float radius = 2.0f;
PhysicsServer3D.ShapeSetData(shapeRid, radius);

var params = new PhysicsShapeQueryParameters3D();
params.ShapeRid = shapeRid;

// Выполняйте физические запросы здесь...

// После завершения выполнения физических запросов освободите форму.
PhysicsServer3D.FreeRid(shapeRid);
```

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform3D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Матрица преобразования запрашиваемой формы.

## Дополнительные методы в дампе Windows

<a id="entry-7f75cec662df20"></a>

### `set_shape(shape: Resource) → void`

[physics_server_3d.cpp, строка 293](../source/servers/6bde356ac604ae.html#f16)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca16dbf45d08e4"></a>

### `get_shape() → Resource`

[physics_server_3d.h, строка 913](../source/servers/3e0ae4d64e9eac.html#f30)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aec2ae9a62d7c1"></a>

### `set_shape_rid(shape: RID) → void`

[physics_server_3d.cpp, строка 299](../source/servers/6bde356ac604ae.html#f17)

Записывает значение свойства `shape_rid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-763faad7c4dfe7"></a>

### `get_shape_rid() → RID`

[physics_server_3d.h, строка 916](../source/servers/3e0ae4d64e9eac.html#f31)

Возвращает значение свойства `shape_rid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cee46efc120bec"></a>

### `set_transform(transform: Transform3D) → void`

[physics_server_3d.h, строка 918](../source/servers/3e0ae4d64e9eac.html#f32)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1767acf69fa4"></a>

### `get_transform() → Transform3D`

[physics_server_3d.h, строка 919](../source/servers/3e0ae4d64e9eac.html#f33)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d32aabf8f2c4c7"></a>

### `set_motion(motion: Vector3) → void`

[physics_server_3d.h, строка 921](../source/servers/3e0ae4d64e9eac.html#f34)

Записывает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f399324b1f266"></a>

### `get_motion() → Vector3`

[physics_server_3d.h, строка 922](../source/servers/3e0ae4d64e9eac.html#f35)

Возвращает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[physics_server_3d.h, строка 924](../source/servers/3e0ae4d64e9eac.html#f36)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[physics_server_3d.h, строка 925](../source/servers/3e0ae4d64e9eac.html#f37)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[physics_server_3d.h, строка 927](../source/servers/3e0ae4d64e9eac.html#f38)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[physics_server_3d.h, строка 928](../source/servers/3e0ae4d64e9eac.html#f39)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6bc309d51eddab"></a>

### `set_exclude(exclude: typedarray::RID) → void`

[physics_server_3d.cpp, строка 306](../source/servers/6bde356ac604ae.html#f18)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eebb261c4434b1"></a>

### `get_exclude() → typedarray::RID`

[physics_server_3d.cpp, строка 313](../source/servers/6bde356ac604ae.html#f19)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-15957887a657d1"></a>

### `set_collide_with_bodies(enable: bool) → void`

[physics_server_3d.h, строка 930](../source/servers/3e0ae4d64e9eac.html#f40)

Записывает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21a5c5780c0d39"></a>

### `is_collide_with_bodies_enabled() → bool`

[physics_server_3d.h, строка 931](../source/servers/3e0ae4d64e9eac.html#f41)

Возвращает значение свойства `collide_with_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23ed24b2cf528a"></a>

### `set_collide_with_areas(enable: bool) → void`

[physics_server_3d.h, строка 933](../source/servers/3e0ae4d64e9eac.html#f42)

Записывает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6d69f9fb8f1c0"></a>

### `is_collide_with_areas_enabled() → bool`

[physics_server_3d.h, строка 934](../source/servers/3e0ae4d64e9eac.html#f43)

Возвращает значение свойства `collide_with_areas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
