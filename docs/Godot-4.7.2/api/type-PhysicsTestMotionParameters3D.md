# PhysicsTestMotionParameters3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsTestMotionParameters3D.xml)

Предоставляет параметры для `PhysicsServer3D.body_test_motion`.

Изменяя различные свойства этого объекта, такие как движение, вы можете настроить параметры для `PhysicsServer3D.body_test_motion`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-116d77374d1090"></a>

### `collide_separation_ray`

Тип `bool` · Запись `set_collide_separation_ray_enabled` · Чтение `is_collide_separation_ray_enabled` · По умолчанию `false`

Если установлено значение `true`, формы типа `PhysicsServer3D.SHAPE_SEPARATION_RAY` используются для обнаружения столкновений и могут остановить движение. Может быть полезно при привязке к земле.
Если установлено значение `false`, формы типа `PhysicsServer3D.SHAPE_SEPARATION_RAY` используются только для разделения при перекрытии с другими телами. Это основное применение форм лучей разделения.

<a id="entry-7478f6705d64ba"></a>

### `exclude_bodies`

Тип `RID[]` · Запись `set_exclude_bodies` · Чтение `get_exclude_bodies` · По умолчанию `[]`

Необязательный массив тела [RID](type-RID.md) для исключения из столкновения. Используйте `CollisionObject3D.get_rid`, чтобы получить [RID](type-RID.md), связанный с узлом, производным от [CollisionObject3D](type-CollisionObject3D.md).

<a id="entry-3de1a2baa7b459"></a>

### `exclude_objects`

Тип `int[]` · Запись `set_exclude_objects` · Чтение `get_exclude_objects` · По умолчанию `[]`

Необязательный массив уникальных идентификаторов экземпляров объектов для исключения из коллизии. См. `Object.get_instance_id`.

<a id="entry-853df824f2ccce"></a>

### `from`

Тип `Transform3D` · Запись `set_from` · Чтение `get_from` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Преобразование в глобальном пространстве, где должно начаться движение. Обычно устанавливается на `Node3D.global_transform` для преобразования текущего тела.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.001`

Увеличивает размер фигур, участвующих в обнаружении столкновений.

<a id="entry-11c8db574a9eae"></a>

### `max_collisions`

Тип `int` · Запись `set_max_collisions` · Чтение `get_max_collisions` · По умолчанию `1`

Максимальное количество возвращаемых столкновений, между `1` и `32`. Всегда возвращает самые глубокие обнаруженные столкновения.

<a id="entry-31ab8ce48ba228"></a>

### `motion`

Тип `Vector3` · Запись `set_motion` · Чтение `get_motion` · По умолчанию `Vector3(0, 0, 0)`

Вектор движения для определения длины и направления проверяемого движения.

<a id="entry-051a49678d75dd"></a>

### `recovery_as_collision`

Тип `bool` · Запись `set_recovery_as_collision_enabled` · Чтение `is_recovery_as_collision_enabled` · По умолчанию `false`

Если установлено значение `true`, любое отклонение от фазы восстановления сообщается как столкновение; это используется, например, [CharacterBody3D](type-CharacterBody3D.md) для улучшения обнаружения пола во время привязки к полу.
Если установлено значение `false`, сообщаются только столкновения, возникающие в результате движения, что обычно является желаемым поведением.

## Дополнительные методы в дампе Windows

<a id="entry-923b0c0450412d"></a>

### `get_from() → Transform3D`

[physics_server_3d.h, строка 951](../source/servers/3e0ae4d64e9eac.html#f45)

Возвращает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ab2f9fc645341"></a>

### `set_from(from: Transform3D) → void`

[physics_server_3d.h, строка 952](../source/servers/3e0ae4d64e9eac.html#f46)

Записывает значение свойства `from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f399324b1f266"></a>

### `get_motion() → Vector3`

[physics_server_3d.h, строка 954](../source/servers/3e0ae4d64e9eac.html#f47)

Возвращает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d32aabf8f2c4c7"></a>

### `set_motion(motion: Vector3) → void`

[physics_server_3d.h, строка 955](../source/servers/3e0ae4d64e9eac.html#f48)

Записывает значение свойства `motion`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[physics_server_3d.h, строка 957](../source/servers/3e0ae4d64e9eac.html#f49)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[physics_server_3d.h, строка 958](../source/servers/3e0ae4d64e9eac.html#f50)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e666e4e46462b2"></a>

### `get_max_collisions() → int`

[physics_server_3d.h, строка 960](../source/servers/3e0ae4d64e9eac.html#f51)

Возвращает значение свойства `max_collisions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3fc4bce68cbec0"></a>

### `set_max_collisions(max_collisions: int) → void`

[physics_server_3d.h, строка 961](../source/servers/3e0ae4d64e9eac.html#f52)

Записывает значение свойства `max_collisions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fa331596620d7"></a>

### `is_collide_separation_ray_enabled() → bool`

[physics_server_3d.h, строка 963](../source/servers/3e0ae4d64e9eac.html#f53)

Возвращает значение свойства `collide_separation_ray`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c7e963180463a"></a>

### `set_collide_separation_ray_enabled(enabled: bool) → void`

[physics_server_3d.h, строка 964](../source/servers/3e0ae4d64e9eac.html#f54)

Записывает значение свойства `collide_separation_ray`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2184d5e32936da"></a>

### `get_exclude_bodies() → typedarray::RID`

[physics_server_3d.cpp, строка 499](../source/servers/6bde356ac604ae.html#f29)

Возвращает значение свойства `exclude_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-42a678ea48b28f"></a>

### `set_exclude_bodies(exclude_list: typedarray::RID) → void`

[physics_server_3d.cpp, строка 511](../source/servers/6bde356ac604ae.html#f30)

Записывает значение свойства `exclude_bodies`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-905d50a5a1b648"></a>

### `get_exclude_objects() → typedarray::int`

[physics_server_3d.cpp, строка 518](../source/servers/6bde356ac604ae.html#f31)

Возвращает значение свойства `exclude_objects`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1d9e548bb30602"></a>

### `set_exclude_objects(exclude_list: typedarray::int) → void`

[physics_server_3d.cpp, строка 530](../source/servers/6bde356ac604ae.html#f32)

Записывает значение свойства `exclude_objects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eae6cc3b0e30f1"></a>

### `is_recovery_as_collision_enabled() → bool`

[physics_server_3d.h, строка 972](../source/servers/3e0ae4d64e9eac.html#f55)

Возвращает значение свойства `recovery_as_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4eeeea99c18cd6"></a>

### `set_recovery_as_collision_enabled(enabled: bool) → void`

[physics_server_3d.h, строка 973](../source/servers/3e0ae4d64e9eac.html#f56)

Записывает значение свойства `recovery_as_collision`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
