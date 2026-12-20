# PhysicsTestMotionParameters2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsTestMotionParameters2D.xml)

Предоставляет параметры для `PhysicsServer2D.body_test_motion`.

Изменяя различные свойства этого объекта, такие как движение, вы можете настроить параметры для `PhysicsServer2D.body_test_motion`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-116d77374d1090"></a>

### `collide_separation_ray`

Тип `bool` · Запись `set_collide_separation_ray_enabled` · Чтение `is_collide_separation_ray_enabled` · По умолчанию `false`

Если установлено значение `true`, формы типа `PhysicsServer2D.SHAPE_SEPARATION_RAY` используются для обнаружения столкновений и могут остановить движение. Может быть полезно при привязке к земле.
Если установлено значение `false`, формы типа `PhysicsServer2D.SHAPE_SEPARATION_RAY` используются только для разделения при перекрытии с другими телами. Это основное применение форм лучей разделения.

<a id="entry-7478f6705d64ba"></a>

### `exclude_bodies`

Тип `RID[]` · Запись `set_exclude_bodies` · Чтение `get_exclude_bodies` · По умолчанию `[]`

Необязательный массив тела [RID](type-RID.md) для исключения из столкновения. Используйте `CollisionObject2D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом, производным от [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-3de1a2baa7b459"></a>

### `exclude_objects`

Тип `int[]` · Запись `set_exclude_objects` · Чтение `get_exclude_objects` · По умолчанию `[]`

Необязательный массив уникальных идентификаторов экземпляров объектов для исключения из коллизии. См. `Object.get_instance_id`.

<a id="entry-853df824f2ccce"></a>

### `from`

Тип `Transform2D` · Запись `set_from` · Чтение `get_from` · По умолчанию `Transform2D(1, 0, 0, 1, 0, 0)`

Преобразование в глобальном пространстве, где должно начаться движение. Обычно устанавливается на `Node2D.global_transform` для преобразования текущего тела.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.08`

Увеличивает размер фигур, участвующих в обнаружении столкновений.

<a id="entry-31ab8ce48ba228"></a>

### `motion`

Тип `Vector2` · Запись `set_motion` · Чтение `get_motion` · По умолчанию `Vector2(0, 0)`

Вектор движения для определения длины и направления проверяемого движения.

<a id="entry-051a49678d75dd"></a>

### `recovery_as_collision`

Тип `bool` · Запись `set_recovery_as_collision_enabled` · Чтение `is_recovery_as_collision_enabled` · По умолчанию `false`

Если установлено значение `true`, любое отклонение от фазы восстановления сообщается как столкновение; это используется, например, [CharacterBody2D](type-CharacterBody2D.md) для улучшения обнаружения пола во время привязки к полу.
Если установлено значение `false`, сообщаются только столкновения, возникающие в результате движения, что обычно является желаемым поведением.

## Дополнительные методы в дампе Windows

<a id="entry-f82baa6827203c"></a>

### `get_from() → Transform2D`

[physics_server_2d.h, строка 748](../source/servers/35b74a9e86562b.html#f44)

Возвращает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3a644bfea07300"></a>

### `set_from(from: Transform2D) → void`

[physics_server_2d.h, строка 749](../source/servers/35b74a9e86562b.html#f45)

Записывает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-175f5729dad75d"></a>

### `get_motion() → Vector2`

[physics_server_2d.h, строка 751](../source/servers/35b74a9e86562b.html#f46)

Возвращает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c9e42d65d04bc"></a>

### `set_motion(motion: Vector2) → void`

[physics_server_2d.h, строка 752](../source/servers/35b74a9e86562b.html#f47)

Записывает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[physics_server_2d.h, строка 754](../source/servers/35b74a9e86562b.html#f48)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[physics_server_2d.h, строка 755](../source/servers/35b74a9e86562b.html#f49)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fa331596620d7"></a>

### `is_collide_separation_ray_enabled() → bool`

[physics_server_2d.h, строка 757](../source/servers/35b74a9e86562b.html#f50)

Возвращает значение свойства `collide_separation_ray`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c7e963180463a"></a>

### `set_collide_separation_ray_enabled(enabled: bool) → void`

[physics_server_2d.h, строка 758](../source/servers/35b74a9e86562b.html#f51)

Записывает значение свойства `collide_separation_ray`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2184d5e32936da"></a>

### `get_exclude_bodies() → typedarray::RID`

[physics_server_2d.cpp, строка 475](../source/servers/4bda34a7f5e967.html#f25)

Возвращает значение свойства `exclude_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-42a678ea48b28f"></a>

### `set_exclude_bodies(exclude_list: typedarray::RID) → void`

[physics_server_2d.cpp, строка 487](../source/servers/4bda34a7f5e967.html#f26)

Записывает значение свойства `exclude_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-905d50a5a1b648"></a>

### `get_exclude_objects() → typedarray::int`

[physics_server_2d.cpp, строка 494](../source/servers/4bda34a7f5e967.html#f27)

Возвращает значение свойства `exclude_objects`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1d9e548bb30602"></a>

### `set_exclude_objects(exclude_list: typedarray::int) → void`

[physics_server_2d.cpp, строка 506](../source/servers/4bda34a7f5e967.html#f28)

Записывает значение свойства `exclude_objects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eae6cc3b0e30f1"></a>

### `is_recovery_as_collision_enabled() → bool`

[physics_server_2d.h, строка 766](../source/servers/35b74a9e86562b.html#f52)

Возвращает значение свойства `recovery_as_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4eeeea99c18cd6"></a>

### `set_recovery_as_collision_enabled(enabled: bool) → void`

[physics_server_2d.h, строка 767](../source/servers/35b74a9e86562b.html#f53)

Записывает значение свойства `recovery_as_collision`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
