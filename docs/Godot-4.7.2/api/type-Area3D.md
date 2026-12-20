# Area3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Area3D.xml)

Область трехмерного пространства, которая обнаруживает другие [CollisionObject3D](type-CollisionObject3D.md), входящие в нее или выходящие из нее.

[Area3D](type-Area3D.md) — это область трехмерного пространства, определяемая одним или несколькими дочерними узлами [CollisionShape3D](type-CollisionShape3D.md) или [CollisionPolygon3D](type-CollisionPolygon3D.md). Он определяет, когда другие [CollisionObject3D](type-CollisionObject3D.md) входят в него или выходят из него, а также отслеживает, какие объекты столкновения еще не вышли из него (т. е. какие из них перекрывают его).
Этот узел также может локально изменять или переопределять физические параметры (гравитация, затухание) и направлять звук на пользовательские аудиошины.
**Примечание:** Области и тела, созданные с помощью [PhysicsServer3D](type-PhysicsServer3D.md), могут не взаимодействовать с [Area3D](type-Area3D.md) так, как ожидается, и могут не испускать сигналы или не отслеживать объекты правильно.
**Предупреждение:** Использование [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) внутри дочернего узла [CollisionShape3D](type-CollisionShape3D.md) этого узла (созданного, например, с помощью параметра **Create Trimesh Collision Sibling** в меню **Mesh**, которое появляется при выборе узла [MeshInstance3D](type-MeshInstance3D.md)) может дать неожиданные результаты, поскольку эта форма столкновения полая. Если это нежелательно, ее следует разделить на несколько [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) или примитивных форм, таких как [BoxShape3D](type-BoxShape3D.md), или в некоторых случаях ее можно заменить на [CollisionPolygon3D](type-CollisionPolygon3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Area2D](../manual/tutorials/physics/using_area_2d.html)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [GUI in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2807)

## Методы

<a id="entry-d7d374f5f6ea78"></a>

### `get_overlapping_areas() → Area3D[]`

[area_3d.cpp, строка 553](../source/scene/f6af9adb8c65a1.html#f44)

Модификаторы `const`

Возвращает список пересекающихся [Area3D](type-Area3D.md)-ов. [Member CollisionObject3D.collision_layer] перекрывающейся области должен быть частью `CollisionObject3D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) этот список изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-740d6a7e239ca9"></a>

### `get_overlapping_bodies() → Node3D[]`

[area_3d.cpp, строка 515](../source/scene/f6af9adb8c65a1.html#f40)

Модификаторы `const`

Возвращает список пересекающихся объектов [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) и [GridMap](type-GridMap.md). [Member CollisionObject3D.collision_layer] перекрывающегося объекта должен быть частью `CollisionObject3D.collision_mask` этой области, чтобы быть обнаруженным.
По соображениям производительности (все столкновения обрабатываются одновременно) этот список изменяется один раз на этапе физики, а не сразу после перемещения объектов. Рекомендуется использовать сигналы.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому не будет возвращать такие объекты.

<a id="entry-29eba56fe97a52"></a>

### `has_overlapping_areas() → bool`

[area_3d.cpp, строка 569](../source/scene/f6af9adb8c65a1.html#f45)

Модификаторы `const`

Возвращает `true`, если пересекает какие-либо [Area3D](type-Area3D.md), в противном случае возвращает `false`. [Member CollisionObject3D.collision_layer] перекрывающейся области должен быть частью `CollisionObject3D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) список перекрывающихся областей изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-393d7c918f27ee"></a>

### `has_overlapping_bodies() → bool`

[area_3d.cpp, строка 532](../source/scene/f6af9adb8c65a1.html#f41)

Модификаторы `const`

Возвращает `true`, если происходит пересечение с любыми объектами [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md), в противном случае возвращает `false`. `CollisionObject3D.collision_layer` перекрывающегося объекта должен быть частью `CollisionObject3D.collision_mask` этой области, чтобы быть обнаруженным.
По соображениям производительности (все столкновения обрабатываются одновременно) список перекрывающихся объектов изменяется один раз на этапе физики, а не сразу после перемещения объектов. Рекомендуется использовать сигналы.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому не будет учитывать такие объекты.

<a id="entry-c754dba0dd8d1a"></a>

### `overlaps_area(area: Node) → bool`

[area_3d.cpp, строка 574](../source/scene/f6af9adb8c65a1.html#f46)

Модификаторы `const`

Возвращает `true`, если заданная [Area3D](type-Area3D.md) пересекает или перекрывает эту [Area3D](type-Area3D.md), `false` в противном случае.
**Примечание:** Результат этого теста не появляется сразу после перемещения объектов. Для производительности список перекрытий обновляется один раз за кадр и перед шагом физики. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-74c21ac349bdee"></a>

### `overlaps_body(body: Node) → bool`

[area_3d.cpp, строка 583](../source/scene/f6af9adb8c65a1.html#f47)

Модификаторы `const`

Возвращает `true`, если заданное физическое тело пересекает или перекрывает этот [Area3D](type-Area3D.md), `false` в противном случае.
Аргумент `body` может быть экземпляром [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md). Хотя GridMap сами по себе не являются физическими телами, они регистрируют свои тайлы с формами столкновений как виртуальное физическое тело.
**Примечание:** Результат этого теста не отображается сразу после перемещения объектов. Для повышения производительности список перекрытий обновляется один раз за кадр и перед шагом физики. Рекомендуется использовать сигналы.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с помощью [SoftBody3D](type-SoftBody3D.md), поэтому в таких случаях будет возвращать `false`.

## Свойства

<a id="entry-f0138763a66835"></a>

### `angular_damp`

Тип `float` · Запись `set_angular_damp` · Чтение `get_angular_damp` · По умолчанию `0.1`

Скорость, с которой объекты прекращают вращаться в этой области. Представляет угловую скорость, потерянную в секунду.
Подробнее о затухании см. `ProjectSettings.physics/3d/default_angular_damp`.

<a id="entry-ff70339f1c2880"></a>

### `angular_damp_space_override`

Тип `int` · Запись `set_angular_damp_space_override_mode` · Чтение `get_angular_damp_space_override_mode` · Перечисление `Area3D.SpaceOverride` · По умолчанию `0`

Режим переопределения для расчетов углового демпфирования в этой области.

<a id="entry-df202b892877e2"></a>

### `audio_bus_name`

Тип `StringName` · Запись `set_audio_bus_name` · Чтение `get_audio_bus_name` · По умолчанию `&"Master"`

Название аудио-шины этой области.

<a id="entry-6569ed1531250a"></a>

### `audio_bus_override`

Тип `bool` · Запись `set_audio_bus_override` · Чтение `is_overriding_audio_bus` · По умолчанию `false`

Если `true`, аудиошина области переопределяет аудиошину по умолчанию.

<a id="entry-7827a522f9fe40"></a>

### `gravity`

Тип `float` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `9.8`

Интенсивность гравитации области (в метрах в секунду в квадрате). Это значение умножает направление гравитации. Это полезно для изменения силы гравитации без изменения ее направления.

<a id="entry-945aceb888e1a5"></a>

### `gravity_direction`

Тип `Vector3` · Запись `set_gravity_direction` · Чтение `get_gravity_direction` · По умолчанию `Vector3(0, -1, 0)`

Вектор силы тяжести области (не нормализован).

<a id="entry-652d1bf5a37310"></a>

### `gravity_point`

Тип `bool` · Запись `set_gravity_is_point` · Чтение `is_gravity_a_point` · По умолчанию `false`

Если `true`, гравитация рассчитывается из точки (задается через `gravity_point_center`). См. также `gravity_space_override`.

<a id="entry-7c2f98258813ff"></a>

### `gravity_point_center`

Тип `Vector3` · Запись `set_gravity_point_center` · Чтение `get_gravity_point_center` · По умолчанию `Vector3(0, -1, 0)`

Если гравитация — это точка (см. [membergravity_point]), то это будет точка притяжения.

<a id="entry-22ec4529487511"></a>

### `gravity_point_unit_distance`

Тип `float` · Запись `set_gravity_point_unit_distance` · Чтение `get_gravity_point_unit_distance` · По умолчанию `0.0`

Расстояние, на котором сила гравитации равна `gravity`. Например, на планете радиусом 100 метров с поверхностной силой гравитации 4,0 м/с² установите `gravity` на 4,0, а единичное расстояние на 100,0. Сила гравитации будет падать в соответствии с законом обратных квадратов, поэтому в этом примере на расстоянии 200 метров от центра сила гравитации составит 1,0 м/с² (в два раза больше расстояния, 1/4 силы гравитации), на расстоянии 50 метров она составит 16,0 м/с² (в два раза больше расстояния, 4x силы гравитации) и т. д. 
Вышесказанное верно только тогда, когда единичное расстояние является положительным числом. Если оно установлено на 0,0, сила гравитации будет постоянной независимо от расстояния.

<a id="entry-b22721d8b5a1dd"></a>

### `gravity_space_override`

Тип `int` · Запись `set_gravity_space_override_mode` · Чтение `get_gravity_space_override_mode` · Перечисление `Area3D.SpaceOverride` · По умолчанию `0`

Режим переопределения для расчетов гравитации в этой области.

<a id="entry-d463c446b4a905"></a>

### `linear_damp`

Тип `float` · Запись `set_linear_damp` · Чтение `get_linear_damp` · По умолчанию `0.1`

Скорость, с которой объекты прекращают движение в этой области. Представляет собой потерю линейной скорости в секунду.
Подробнее о затухании см. `ProjectSettings.physics/3d/default_linear_damp`.

<a id="entry-b61596b7eacccc"></a>

### `linear_damp_space_override`

Тип `int` · Запись `set_linear_damp_space_override_mode` · Чтение `get_linear_damp_space_override_mode` · Перечисление `Area3D.SpaceOverride` · По умолчанию `0`

Режим переопределения для расчетов линейного затухания в этой области.

<a id="entry-8a2ebc53b0faf7"></a>

### `monitorable`

Тип `bool` · Запись `set_monitorable` · Чтение `is_monitorable` · По умолчанию `true`

Если `true`, другие области мониторинга могут обнаружить эту область.

<a id="entry-a327f7d4288bfa"></a>

### `monitoring`

Тип `bool` · Запись `set_monitoring` · Чтение `is_monitoring` · По умолчанию `true`

Если `true`, область обнаруживает входящие и выходящие из нее тела или области.

<a id="entry-27ec1fb58a5382"></a>

### `priority`

Тип `int` · Запись `set_priority` · Чтение `get_priority` · По умолчанию `0`

Приоритет области. Области с более высоким приоритетом обрабатываются в первую очередь. Физика [World3D](type-World3D.md) всегда обрабатывается в последнюю очередь, после всех областей.

<a id="entry-d95ff002cea637"></a>

### `reverb_bus_amount`

Тип `float` · Запись `set_reverb_amount` · Чтение `get_reverb_amount` · По умолчанию `0.0`

Степень, в которой эта область применяет реверберацию к связанному с ней аудио. Диапазон от `0` до `1` с точностью `0.1`.

<a id="entry-fad4a304912db9"></a>

### `reverb_bus_enabled`

Тип `bool` · Запись `set_use_reverb_bus` · Чтение `is_using_reverb_bus` · По умолчанию `false`

Если `true`, область применяет реверберацию (reverb) к связанному с ней звуку.

<a id="entry-720ecbc1217266"></a>

### `reverb_bus_name`

Тип `StringName` · Запись `set_reverb_bus_name` · Чтение `get_reverb_bus_name` · По умолчанию `&"Master"`

Имя шины реверберации, используемой для звука, связанного с этой областью.

<a id="entry-40d2447baa34e5"></a>

### `reverb_bus_uniformity`

Тип `float` · Запись `set_reverb_uniformity` · Чтение `get_reverb_uniformity` · По умолчанию `0.0`

Степень, в которой реверберация этой области является равномерным эффектом. Диапазон от `0` до `1` с точностью `0.1`.

<a id="entry-23eb09f2a4bf65"></a>

### `wind_attenuation_factor`

Тип `float` · Запись `set_wind_attenuation_factor` · Чтение `get_wind_attenuation_factor` · По умолчанию `0.0`

Экспоненциальная скорость, с которой сила ветра уменьшается с расстоянием от ее источника.
**Примечание:** Эта сила ветра применяется только к узлам [SoftBody3D](type-SoftBody3D.md). Другие физические тела в настоящее время не подвержены влиянию ветра.

<a id="entry-3fa1f3a11ad3f2"></a>

### `wind_force_magnitude`

Тип `float` · Запись `set_wind_force_magnitude` · Чтение `get_wind_force_magnitude` · По умолчанию `0.0`

Величина силы ветра, специфичной для данной области.
**Примечание:** Эта сила ветра применяется только к узлам [SoftBody3D](type-SoftBody3D.md). Другие физические тела в настоящее время не подвержены влиянию ветра.

<a id="entry-7fae45294a79ff"></a>

### `wind_source_path`

Тип `NodePath` · Запись `set_wind_source_path` · Чтение `get_wind_source_path` · По умолчанию `NodePath("")`

[Node3D](type-Node3D.md), который используется для указания направления и источника силы ветра, специфичной для области. Направление противоположно оси z локального преобразования [Node3D](type-Node3D.md), а его источник является источником локального преобразования [Node3D](type-Node3D.md).
**Примечание:** Эта сила ветра применяется только к узлам [SoftBody3D](type-SoftBody3D.md). Другие физические тела в настоящее время не подвержены влиянию ветра.

## Сигналы

<a id="entry-5e888cb2de181f"></a>

### `area_entered(area: Area3D)`

Выдается, когда полученный `area` входит в эту область. Требуется, чтобы `monitoring` был установлен в `true`.

<a id="entry-704b4ee47e294c"></a>

### `area_exited(area: Area3D)`

Выдается, когда полученная `area` выходит из этой области. Требует, чтобы `monitoring` был установлен на `true`.

<a id="entry-3cc5f5afaf6df0"></a>

### `area_shape_entered(area_rid: RID, area: Area3D, area_shape_index: int, local_shape_index: int)`

Выдается, когда [Shape3D](type-Shape3D.md) полученного `area` входит в форму этой области. Требует, чтобы `monitoring` был установлен в `true`.
`local_shape_index` и `area_shape_index` содержат индексы взаимодействующих фигур из этой области и другой области соответственно. `area_rid` содержит [RID](type-RID.md) другой области. Эти значения можно использовать с [PhysicsServer3D](type-PhysicsServer3D.md).
**Пример:** Получить узел [CollisionShape3D](type-CollisionShape3D.md) из индекса формы:



```gdscript
var other_shape_owner = area.shape_find_owner(area_shape_index)
var other_shape_node = area.shape_owner_get_owner(other_shape_owner)

var local_shape_owner = shape_find_owner(local_shape_index)
var local_shape_node = shape_owner_get_owner(local_shape_owner)
```

<a id="entry-77c053dcde2051"></a>

### `area_shape_exited(area_rid: RID, area: Area3D, area_shape_index: int, local_shape_index: int)`

Выдается, когда [Shape3D](type-Shape3D.md) полученной `area` выходит из формы этой области. Требует, чтобы `monitoring` был установлен на `true`.
См. также `area_shape_entered`.

<a id="entry-f0e91695d64066"></a>

### `body_entered(body: Node3D)`

Сигнал генерируется, когда полученный `body` попадает в эту область. `body` может быть [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md). [GridMap](type-GridMap.md) обнаруживаются, если в их [MeshLibrary](type-MeshLibrary.md) настроены формы столкновений. Требуется установить `monitoring` в значение `true`.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому в таких случаях этот сигнал не будет генерироваться.

<a id="entry-30e6e2bfbd54d9"></a>

### `body_exited(body: Node3D)`

Сигнал генерируется, когда полученный `body` выходит за пределы этой области. `body` может быть [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md). [GridMap](type-GridMap.md) обнаруживаются, если в их [MeshLibrary](type-MeshLibrary.md) настроены формы столкновений. Требуется установить `monitoring` в значение `true`.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому в таких случаях этот сигнал не будет генерироваться.

<a id="entry-82cd0a220b2cde"></a>

### `body_shape_entered(body_rid: RID, body: Node3D, body_shape_index: int, local_shape_index: int)`

Сигнал генерируется, когда объект [Shape3D](type-Shape3D.md) из полученного объекта `body` входит в фигуру этой области. `body` может быть объектом [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md). Объекты [GridMap](type-GridMap.md) обнаруживаются, если в их [MeshLibrary](type-MeshLibrary.md) настроены формы столкновений. Требуется установить `monitoring` в значение `true`.
`local_shape_index` и `body_shape_index` содержат индексы взаимодействующих фигур из этой области и взаимодействующего тела соответственно. `body_rid` содержит [RID](type-RID.md) тела. Эти значения можно использовать с [PhysicsServer3D](type-PhysicsServer3D.md).
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому в таких случаях этот сигнал не будет генерироваться.
**Пример:** Получить узел [CollisionShape3D](type-CollisionShape3D.md) по индексу формы:



```gdscript
var body_shape_owner = body.shape_find_owner(body_shape_index)
var body_shape_node = body.shape_owner_get_owner(body_shape_owner)

var local_shape_owner = shape_find_owner(local_shape_index)
var local_shape_node = shape_owner_get_owner(local_shape_owner)
```

<a id="entry-8bcfd8929b14e9"></a>

### `body_shape_exited(body_rid: RID, body: Node3D, body_shape_index: int, local_shape_index: int)`

Сигнал генерируется, когда [Shape3D](type-Shape3D.md) полученного `body` выходит за пределы области. `body` может быть [PhysicsBody3D](type-PhysicsBody3D.md), [SoftBody3D](type-SoftBody3D.md) или [GridMap](type-GridMap.md). [GridMap](type-GridMap.md) обнаруживаются, если в их [MeshLibrary](type-MeshLibrary.md) настроены формы столкновений. Требуется установить `monitoring` в значение `true`.
См. также `body_shape_entered`.
**Примечание:** Godot Physics не поддерживает сообщение о перекрытиях с [SoftBody3D](type-SoftBody3D.md), поэтому в таких случаях этот сигнал не будет генерироваться.

## Константы и перечисления

<a id="entry-477a311e508b12"></a>

### `SPACE_OVERRIDE_DISABLED`

Значение `0` · Перечисление `SpaceOverride`

Эта область не влияет на гравитацию/демпфирование.

<a id="entry-d32b65283b3086"></a>

### `SPACE_OVERRIDE_COMBINE`

Значение `1` · Перечисление `SpaceOverride`

Эта область добавляет свои значения гравитации/затухания ко всему, что было рассчитано до сих пор (в порядке `priority`).

<a id="entry-e093dbc1bdb6d4"></a>

### `SPACE_OVERRIDE_COMBINE_REPLACE`

Значение `2` · Перечисление `SpaceOverride`

Эта область добавляет свои значения гравитации/демпфирования ко всему, что было рассчитано до сих пор (в порядке `priority`), игнорируя любые области с более низким приоритетом.

<a id="entry-45943899385187"></a>

### `SPACE_OVERRIDE_REPLACE`

Значение `3` · Перечисление `SpaceOverride`

Эта область заменяет любую гравитацию/демпфирование, даже значения по умолчанию, игнорируя любые области с более низким приоритетом.

<a id="entry-0fb2c085957467"></a>

### `SPACE_OVERRIDE_REPLACE_COMBINE`

Значение `4` · Перечисление `SpaceOverride`

Эта область заменяет все рассчитанные до сих пор значения гравитации/демпфирования (в порядке `priority`), но продолжает рассчитывать остальные области.

## Дополнительные методы в дампе Windows

<a id="entry-8a6435b001064f"></a>

### `set_gravity_space_override_mode(space_override_mode: enum::Area3D.SpaceOverride) → void`

[area_3d.cpp, строка 38](../source/scene/f6af9adb8c65a1.html#f0)

Записывает значение свойства `gravity_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91ae47f53a4285"></a>

### `get_gravity_space_override_mode() → enum::Area3D.SpaceOverride`

[area_3d.cpp, строка 43](../source/scene/f6af9adb8c65a1.html#f1)

Возвращает значение свойства `gravity_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2413293bd1b9d"></a>

### `set_gravity_is_point(enable: bool) → void`

[area_3d.cpp, строка 47](../source/scene/f6af9adb8c65a1.html#f2)

Записывает значение свойства `gravity_point`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0654758dc42b57"></a>

### `is_gravity_a_point() → bool`

[area_3d.cpp, строка 52](../source/scene/f6af9adb8c65a1.html#f3)

Возвращает значение свойства `gravity_point`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b262161170ac2"></a>

### `set_gravity_point_unit_distance(distance_scale: float) → void`

[area_3d.cpp, строка 56](../source/scene/f6af9adb8c65a1.html#f4)

Записывает значение свойства `gravity_point_unit_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8561f115319c3c"></a>

### `get_gravity_point_unit_distance() → float`

[area_3d.cpp, строка 61](../source/scene/f6af9adb8c65a1.html#f5)

Возвращает значение свойства `gravity_point_unit_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-afe7f3d97f985a"></a>

### `set_gravity_point_center(center: Vector3) → void`

[area_3d.cpp, строка 65](../source/scene/f6af9adb8c65a1.html#f6)

Записывает значение свойства `gravity_point_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0f5b4ca673a444"></a>

### `get_gravity_point_center() → Vector3`

[area_3d.cpp, строка 70](../source/scene/f6af9adb8c65a1.html#f7)

Возвращает значение свойства `gravity_point_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d59eb6030ece42"></a>

### `set_gravity_direction(direction: Vector3) → void`

[area_3d.cpp, строка 74](../source/scene/f6af9adb8c65a1.html#f8)

Записывает значение свойства `gravity_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-24242adfe34bd1"></a>

### `get_gravity_direction() → Vector3`

[area_3d.cpp, строка 79](../source/scene/f6af9adb8c65a1.html#f9)

Возвращает значение свойства `gravity_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5aa74958904c1a"></a>

### `set_gravity(gravity: float) → void`

[area_3d.cpp, строка 83](../source/scene/f6af9adb8c65a1.html#f10)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad96adbf5f373d"></a>

### `get_gravity() → float`

[area_3d.cpp, строка 88](../source/scene/f6af9adb8c65a1.html#f11)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fcbd5a1e368244"></a>

### `set_linear_damp_space_override_mode(space_override_mode: enum::Area3D.SpaceOverride) → void`

[area_3d.cpp, строка 92](../source/scene/f6af9adb8c65a1.html#f12)

Записывает значение свойства `linear_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-074f6c278fc198"></a>

### `get_linear_damp_space_override_mode() → enum::Area3D.SpaceOverride`

[area_3d.cpp, строка 97](../source/scene/f6af9adb8c65a1.html#f13)

Возвращает значение свойства `linear_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d75b2ff0a64c98"></a>

### `set_angular_damp_space_override_mode(space_override_mode: enum::Area3D.SpaceOverride) → void`

[area_3d.cpp, строка 101](../source/scene/f6af9adb8c65a1.html#f14)

Записывает значение свойства `angular_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eac3b7f55fa2fa"></a>

### `get_angular_damp_space_override_mode() → enum::Area3D.SpaceOverride`

[area_3d.cpp, строка 106](../source/scene/f6af9adb8c65a1.html#f15)

Возвращает значение свойства `angular_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0da76c7fb48022"></a>

### `set_angular_damp(angular_damp: float) → void`

[area_3d.cpp, строка 119](../source/scene/f6af9adb8c65a1.html#f18)

Записывает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98acccaaebd58b"></a>

### `get_angular_damp() → float`

[area_3d.cpp, строка 124](../source/scene/f6af9adb8c65a1.html#f19)

Возвращает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad2deea260c157"></a>

### `set_linear_damp(linear_damp: float) → void`

[area_3d.cpp, строка 110](../source/scene/f6af9adb8c65a1.html#f16)

Записывает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f1942c6adcecc"></a>

### `get_linear_damp() → float`

[area_3d.cpp, строка 115](../source/scene/f6af9adb8c65a1.html#f17)

Возвращает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-172171612e160f"></a>

### `set_priority(priority: int) → void`

[area_3d.cpp, строка 128](../source/scene/f6af9adb8c65a1.html#f20)

Записывает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f43bedd46ae6db"></a>

### `get_priority() → int`

[area_3d.cpp, строка 133](../source/scene/f6af9adb8c65a1.html#f21)

Возвращает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a268355c5cc8"></a>

### `set_wind_force_magnitude(wind_force_magnitude: float) → void`

[area_3d.cpp, строка 137](../source/scene/f6af9adb8c65a1.html#f22)

Записывает значение свойства `wind_force_magnitude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc492d3a1d8987"></a>

### `get_wind_force_magnitude() → float`

[area_3d.cpp, строка 144](../source/scene/f6af9adb8c65a1.html#f23)

Возвращает значение свойства `wind_force_magnitude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-69929e1bee70d5"></a>

### `set_wind_attenuation_factor(wind_attenuation_factor: float) → void`

[area_3d.cpp, строка 148](../source/scene/f6af9adb8c65a1.html#f24)

Записывает значение свойства `wind_attenuation_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5260171724e5ff"></a>

### `get_wind_attenuation_factor() → float`

[area_3d.cpp, строка 155](../source/scene/f6af9adb8c65a1.html#f25)

Возвращает значение свойства `wind_attenuation_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-69dfcfeaf555a5"></a>

### `set_wind_source_path(wind_source_path: NodePath) → void`

[area_3d.cpp, строка 159](../source/scene/f6af9adb8c65a1.html#f26)

Записывает значение свойства `wind_source_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef1a89a5b4b6a5"></a>

### `get_wind_source_path() → NodePath`

[area_3d.cpp, строка 166](../source/scene/f6af9adb8c65a1.html#f27)

Возвращает значение свойства `wind_source_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f64b79c0adb6c0"></a>

### `set_monitorable(enable: bool) → void`

[area_3d.cpp, строка 537](../source/scene/f6af9adb8c65a1.html#f42)

Записывает значение свойства `monitorable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-84768b2e28e654"></a>

### `is_monitorable() → bool`

[area_3d.cpp, строка 549](../source/scene/f6af9adb8c65a1.html#f43)

Возвращает значение свойства `monitorable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2558f59b6eb6b3"></a>

### `set_monitoring(enable: bool) → void`

[area_3d.cpp, строка 381](../source/scene/f6af9adb8c65a1.html#f35)

Записывает значение свойства `monitoring`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55a18b329604ba"></a>

### `is_monitoring() → bool`

[area_3d.cpp, строка 511](../source/scene/f6af9adb8c65a1.html#f39)

Возвращает значение свойства `monitoring`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94f065f0eb7b93"></a>

### `set_audio_bus_override(enable: bool) → void`

[area_3d.cpp, строка 592](../source/scene/f6af9adb8c65a1.html#f48)

Записывает значение свойства `audio_bus_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13c3c23a7dfe73"></a>

### `is_overriding_audio_bus() → bool`

[area_3d.cpp, строка 596](../source/scene/f6af9adb8c65a1.html#f49)

Возвращает значение свойства `audio_bus_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0063025eccbb6e"></a>

### `set_audio_bus_name(name: StringName) → void`

[area_3d.cpp, строка 600](../source/scene/f6af9adb8c65a1.html#f50)

Записывает значение свойства `audio_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-735af4c7afd8e7"></a>

### `get_audio_bus_name() → StringName`

[area_3d.cpp, строка 604](../source/scene/f6af9adb8c65a1.html#f51)

Возвращает значение свойства `audio_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-34878ae0ab8f22"></a>

### `set_use_reverb_bus(enable: bool) → void`

[area_3d.cpp, строка 613](../source/scene/f6af9adb8c65a1.html#f52)

Записывает значение свойства `reverb_bus_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-749eef0440a5d6"></a>

### `is_using_reverb_bus() → bool`

[area_3d.cpp, строка 617](../source/scene/f6af9adb8c65a1.html#f53)

Возвращает значение свойства `reverb_bus_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9866fc090aba92"></a>

### `set_reverb_bus_name(name: StringName) → void`

[area_3d.cpp, строка 621](../source/scene/f6af9adb8c65a1.html#f54)

Записывает значение свойства `reverb_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e193b457df2c9"></a>

### `get_reverb_bus_name() → StringName`

[area_3d.cpp, строка 625](../source/scene/f6af9adb8c65a1.html#f55)

Возвращает значение свойства `reverb_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89edaf5429208c"></a>

### `set_reverb_amount(amount: float) → void`

[area_3d.cpp, строка 634](../source/scene/f6af9adb8c65a1.html#f56)

Записывает значение свойства `reverb_bus_amount`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6715349a425c75"></a>

### `get_reverb_amount() → float`

[area_3d.cpp, строка 638](../source/scene/f6af9adb8c65a1.html#f57)

Возвращает значение свойства `reverb_bus_amount`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d166865fbafe21"></a>

### `set_reverb_uniformity(amount: float) → void`

[area_3d.cpp, строка 642](../source/scene/f6af9adb8c65a1.html#f58)

Записывает значение свойства `reverb_bus_uniformity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6b2a707d45096d"></a>

### `get_reverb_uniformity() → float`

[area_3d.cpp, строка 646](../source/scene/f6af9adb8c65a1.html#f59)

Возвращает значение свойства `reverb_bus_uniformity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/area_3d.cpp](../source/scene/f6af9adb8c65a1.html)
