# Area2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Area2D.xml)

Область 2D пространства, которая обнаруживает другие [CollisionObject2D](type-CollisionObject2D.md), входящие в нее или выходящие из нее.

[Area2D](type-Area2D.md) — это область двумерного пространства, определяемая одним или несколькими дочерними узлами [CollisionShape2D](type-CollisionShape2D.md) или [CollisionPolygon2D](type-CollisionPolygon2D.md). Он определяет, когда другие [CollisionObject2D](type-CollisionObject2D.md) входят в него или выходят из него, а также отслеживает, какие объекты столкновения еще не вышли из него (т. е. какие из них перекрывают его).
Этот узел также может локально изменять или переопределять физические параметры (гравитация, затухание) и направлять звук на пользовательские аудиошины.
**Примечание:** Области и тела, созданные с помощью [PhysicsServer2D](type-PhysicsServer2D.md), могут не взаимодействовать с [Area2D](type-Area2D.md)-ми так, как ожидается, и могут не испускать сигналы или не отслеживать объекты правильно.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Area2D](../manual/tutorials/physics/using_area_2d.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)
- [2D Pong Demo](https://godotengine.org/asset-library/asset/2728)
- [2D Platformer Demo](https://godotengine.org/asset-library/asset/2727)

## Методы

<a id="entry-a13fb53de1d5aa"></a>

### `get_overlapping_areas() → Area2D[]`

[area_2d.cpp, строка 480](../source/scene/4ab9db6023b70b.html#f35)

Модификаторы `const`

Возвращает список пересекающихся [Area2D](type-Area2D.md). [Member CollisionObject2D.collision_layer] перекрывающейся области должен быть частью `CollisionObject2D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) этот список изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-aeabb5423c5a02"></a>

### `get_overlapping_bodies() → Node2D[]`

[area_2d.cpp, строка 463](../source/scene/4ab9db6023b70b.html#f34)

Модификаторы `const`

Возвращает список пересекающихся [PhysicsBody2D](type-PhysicsBody2D.md) и [TileMap](type-TileMap.md). [Member CollisionObject2D.collision_layer] перекрывающегося тела должен быть частью `CollisionObject2D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) этот список изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-29eba56fe97a52"></a>

### `has_overlapping_areas() → bool`

[area_2d.cpp, строка 502](../source/scene/4ab9db6023b70b.html#f37)

Модификаторы `const`

Возвращает `true`, если пересекает какие-либо [Area2D](type-Area2D.md)-ы, в противном случае возвращает `false`. [Member CollisionObject2D.collision_layer] перекрывающейся области должен быть частью `CollisionObject2D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) список перекрывающихся областей изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-393d7c918f27ee"></a>

### `has_overlapping_bodies() → bool`

[area_2d.cpp, строка 497](../source/scene/4ab9db6023b70b.html#f36)

Модификаторы `const`

Возвращает `true`, если пересекает любые [PhysicsBody2D](type-PhysicsBody2D.md)-ы или [TileMap](type-TileMap.md)-ми, в противном случае возвращает `false`. [Member CollisionObject2D.collision_layer] перекрывающего тела должен быть частью `CollisionObject2D.collision_mask` этой области, чтобы быть обнаруженным.
Из соображений производительности (все столкновения обрабатываются одновременно) список перекрывающихся тел изменяется один раз во время шага физики, а не сразу после перемещения объектов. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-c754dba0dd8d1a"></a>

### `overlaps_area(area: Node) → bool`

[area_2d.cpp, строка 507](../source/scene/4ab9db6023b70b.html#f38)

Модификаторы `const`

Возвращает `true`, если заданная [Area2D](type-Area2D.md) пересекает или перекрывает эту [Area2D](type-Area2D.md), `false` в противном случае.
**Примечание:** Результат этого теста не появляется сразу после перемещения объектов. Для производительности список перекрытий обновляется один раз за кадр и перед шагом физики. Рассмотрите возможность использования сигналов вместо этого.

<a id="entry-74c21ac349bdee"></a>

### `overlaps_body(body: Node) → bool`

[area_2d.cpp, строка 516](../source/scene/4ab9db6023b70b.html#f39)

Модификаторы `const`

Возвращает `true`, если указанное физическое тело пересекается или перекрывается с этой областью ([Area2D](type-Area2D.md)), иначе `false`. 
**Примечание:** Результат этого теста не обновляется мгновенно после перемещения объектов. Для производительности список перекрытий обновляется один раз за кадр и перед шагом физики. Рекомендуется использовать сигналы. 
Аргумент `body` может быть либо [PhysicsBody2D](type-PhysicsBody2D.md), либо экземпляром [TileMap](type-TileMap.md). Хотя TileMap сам по себе не является физическим телом, он регистрирует свои тайлы с коллизиями как виртуальное физическое тело.

## Свойства

<a id="entry-f0138763a66835"></a>

### `angular_damp`

Тип `float` · Запись `set_angular_damp` · Чтение `get_angular_damp` · По умолчанию `1.0`

Скорость, с которой объекты прекращают вращаться в этой области. Представляет угловую скорость, потерянную в секунду.
Подробнее о затухании см. `ProjectSettings.physics/2d/default_angular_damp`.

<a id="entry-ff70339f1c2880"></a>

### `angular_damp_space_override`

Тип `int` · Запись `set_angular_damp_space_override_mode` · Чтение `get_angular_damp_space_override_mode` · Перечисление `Area2D.SpaceOverride` · По умолчанию `0`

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

Тип `float` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `980.0`

Интенсивность гравитации области (в пикселях в секунду в квадрате). Это значение умножает направление гравитации. Это полезно для изменения силы гравитации без изменения ее направления.

<a id="entry-945aceb888e1a5"></a>

### `gravity_direction`

Тип `Vector2` · Запись `set_gravity_direction` · Чтение `get_gravity_direction` · По умолчанию `Vector2(0, 1)`

Вектор силы тяжести области (не нормализован).

<a id="entry-652d1bf5a37310"></a>

### `gravity_point`

Тип `bool` · Запись `set_gravity_is_point` · Чтение `is_gravity_a_point` · По умолчанию `false`

Если `true`, гравитация рассчитывается из точки (задается через `gravity_point_center`). См. также `gravity_space_override`.

<a id="entry-7c2f98258813ff"></a>

### `gravity_point_center`

Тип `Vector2` · Запись `set_gravity_point_center` · Чтение `get_gravity_point_center` · По умолчанию `Vector2(0, 1)`

Если гравитация — это точка (см. [membergravity_point]), то это будет точка притяжения.

<a id="entry-22ec4529487511"></a>

### `gravity_point_unit_distance`

Тип `float` · Запись `set_gravity_point_unit_distance` · Чтение `get_gravity_point_unit_distance` · По умолчанию `0.0`

Расстояние, на котором сила гравитации равна `gravity`. Например, на планете радиусом 100 пикселей с поверхностной силой гравитации 4,0 px/s² установите `gravity` на 4,0, а единичное расстояние на 100,0. Сила гравитации будет уменьшаться в соответствии с законом обратных квадратов, поэтому в этом примере на расстоянии 200 пикселей от центра сила гравитации будет равна 1,0 px/s² (в два раза больше расстояния, 1/4 силы гравитации), на расстоянии 50 пикселей она будет равна 16,0 px/s² (в два раза больше расстояния, 4x силы гравитации) и т. д. 
Вышесказанное верно только в том случае, если единичное расстояние является положительным числом. Если установлено значение 0,0, сила гравитации будет постоянной независимо от расстояния.

<a id="entry-b22721d8b5a1dd"></a>

### `gravity_space_override`

Тип `int` · Запись `set_gravity_space_override_mode` · Чтение `get_gravity_space_override_mode` · Перечисление `Area2D.SpaceOverride` · По умолчанию `0`

Режим переопределения для расчетов гравитации в этой области.

<a id="entry-d463c446b4a905"></a>

### `linear_damp`

Тип `float` · Запись `set_linear_damp` · Чтение `get_linear_damp` · По умолчанию `0.1`

Скорость, с которой объекты прекращают движение в этой области. Представляет собой потерю линейной скорости в секунду.
Подробнее о затухании см. `ProjectSettings.physics/2d/default_linear_damp`.

<a id="entry-b61596b7eacccc"></a>

### `linear_damp_space_override`

Тип `int` · Запись `set_linear_damp_space_override_mode` · Чтение `get_linear_damp_space_override_mode` · Перечисление `Area2D.SpaceOverride` · По умолчанию `0`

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

Приоритет области. Области с более высоким приоритетом обрабатываются в первую очередь. Физика [World2D](type-World2D.md) всегда обрабатывается в последнюю очередь, после всех областей.

## Сигналы

<a id="entry-38aee65e1d2bd0"></a>

### `area_entered(area: Area2D)`

Выдается, когда полученный `area` входит в эту область. Требуется, чтобы `monitoring` был установлен в `true`.

<a id="entry-19ca3991794678"></a>

### `area_exited(area: Area2D)`

Выдается, когда полученная `area` выходит из этой области. Требует, чтобы `monitoring` был установлен на `true`.

<a id="entry-f16c8a1fc7a823"></a>

### `area_shape_entered(area_rid: RID, area: Area2D, area_shape_index: int, local_shape_index: int)`

Выдается, когда [Shape2D](type-Shape2D.md) полученного `area` входит в форму этой области. Требует, чтобы `monitoring` был установлен в `true`.
`local_shape_index` и `area_shape_index` содержат индексы взаимодействующих фигур из этой области и другой области соответственно. `area_rid` содержит [RID](type-RID.md) другой области. Эти значения можно использовать с [PhysicsServer2D](type-PhysicsServer2D.md).
**Пример:** Получить узел [CollisionShape2D](type-CollisionShape2D.md) из индекса формы:



```gdscript
var other_shape_owner = area.shape_find_owner(area_shape_index)
var other_shape_node = area.shape_owner_get_owner(other_shape_owner)

var local_shape_owner = shape_find_owner(local_shape_index)
var local_shape_node = shape_owner_get_owner(local_shape_owner)
```

<a id="entry-7a15968ddf1956"></a>

### `area_shape_exited(area_rid: RID, area: Area2D, area_shape_index: int, local_shape_index: int)`

Выдается, когда [Shape2D](type-Shape2D.md) полученной `area` выходит из формы этой области. Требует, чтобы `monitoring` был установлен на `true`.
См. также `area_shape_entered`.

<a id="entry-4acaca672fe099"></a>

### `body_entered(body: Node2D)`

Вызывается, когда полученное `body` попадает в эту область. `body` может быть [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). [TileMap](type-TileMap.md) обнаруживаются, если их [TileSet](type-TileSet.md) имеет настроенные формы столкновений. Требует, чтобы `monitoring` был установлен на `true`.

<a id="entry-9cf2a9d027c27c"></a>

### `body_exited(body: Node2D)`

Вызывается, когда полученное `body` покидает эту область. `body` может быть [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). [TileMap](type-TileMap.md) обнаруживаются, если их [TileSet](type-TileSet.md) имеет настроенные формы столкновений. Требует, чтобы `monitoring` был установлен на `true`.

<a id="entry-f9fa3603d95164"></a>

### `body_shape_entered(body_rid: RID, body: Node2D, body_shape_index: int, local_shape_index: int)`

Вызывается, когда [Shape2D](type-Shape2D.md) полученного `body` входит в форму этой области. `body` может быть [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). [TileMap](type-TileMap.md) обнаруживаются, если их [TileSet](type-TileSet.md) имеет настроенные формы столкновений. Требует, чтобы `monitoring` был установлен на `true`.
`local_shape_index` и `body_shape_index` содержат индексы взаимодействующих фигур из этой области и взаимодействующего тела соответственно. `body_rid` содержит [RID](type-RID.md) тела. Эти значения можно использовать с [PhysicsServer2D](type-PhysicsServer2D.md).
**Пример:** Получить узел [CollisionShape2D](type-CollisionShape2D.md) из индекса формы:



```gdscript
var body_shape_owner = body.shape_find_owner(body_shape_index)
var body_shape_node = body.shape_owner_get_owner(body_shape_owner)

var local_shape_owner = shape_find_owner(local_shape_index)
var local_shape_node = shape_owner_get_owner(local_shape_owner)
```

<a id="entry-6bd9f3175bf3f6"></a>

### `body_shape_exited(body_rid: RID, body: Node2D, body_shape_index: int, local_shape_index: int)`

Выдается, когда [Shape2D](type-Shape2D.md) полученного `body` выходит из формы этой области. `body` может быть [PhysicsBody2D](type-PhysicsBody2D.md) или [TileMap](type-TileMap.md). [TileMap](type-TileMap.md) обнаруживаются, если их [TileSet](type-TileSet.md) имеет настроенные формы столкновений. Требует, чтобы `monitoring` был установлен на `true`.
См. также `body_shape_entered`.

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

<a id="entry-20528e64f75270"></a>

### `set_gravity_space_override_mode(space_override_mode: enum::Area2D.SpaceOverride) → void`

[area_2d.cpp, строка 38](../source/scene/4ab9db6023b70b.html#f0)

Записывает значение свойства `gravity_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b9c08660f414d"></a>

### `get_gravity_space_override_mode() → enum::Area2D.SpaceOverride`

[area_2d.cpp, строка 43](../source/scene/4ab9db6023b70b.html#f1)

Возвращает значение свойства `gravity_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2413293bd1b9d"></a>

### `set_gravity_is_point(enable: bool) → void`

[area_2d.cpp, строка 47](../source/scene/4ab9db6023b70b.html#f2)

Записывает значение свойства `gravity_point`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0654758dc42b57"></a>

### `is_gravity_a_point() → bool`

[area_2d.cpp, строка 52](../source/scene/4ab9db6023b70b.html#f3)

Возвращает значение свойства `gravity_point`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b262161170ac2"></a>

### `set_gravity_point_unit_distance(distance_scale: float) → void`

[area_2d.cpp, строка 56](../source/scene/4ab9db6023b70b.html#f4)

Записывает значение свойства `gravity_point_unit_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8561f115319c3c"></a>

### `get_gravity_point_unit_distance() → float`

[area_2d.cpp, строка 61](../source/scene/4ab9db6023b70b.html#f5)

Возвращает значение свойства `gravity_point_unit_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38429a5fd35511"></a>

### `set_gravity_point_center(center: Vector2) → void`

[area_2d.cpp, строка 65](../source/scene/4ab9db6023b70b.html#f6)

Записывает значение свойства `gravity_point_center`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ffe09522cfa776"></a>

### `get_gravity_point_center() → Vector2`

[area_2d.cpp, строка 70](../source/scene/4ab9db6023b70b.html#f7)

Возвращает значение свойства `gravity_point_center`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d993c46586d624"></a>

### `set_gravity_direction(direction: Vector2) → void`

[area_2d.cpp, строка 74](../source/scene/4ab9db6023b70b.html#f8)

Записывает значение свойства `gravity_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-76e9fe7127c8e2"></a>

### `get_gravity_direction() → Vector2`

[area_2d.cpp, строка 79](../source/scene/4ab9db6023b70b.html#f9)

Возвращает значение свойства `gravity_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5aa74958904c1a"></a>

### `set_gravity(gravity: float) → void`

[area_2d.cpp, строка 83](../source/scene/4ab9db6023b70b.html#f10)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad96adbf5f373d"></a>

### `get_gravity() → float`

[area_2d.cpp, строка 88](../source/scene/4ab9db6023b70b.html#f11)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70d8ac68a68e4a"></a>

### `set_linear_damp_space_override_mode(space_override_mode: enum::Area2D.SpaceOverride) → void`

[area_2d.cpp, строка 92](../source/scene/4ab9db6023b70b.html#f12)

Записывает значение свойства `linear_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e99b3aede6112c"></a>

### `get_linear_damp_space_override_mode() → enum::Area2D.SpaceOverride`

[area_2d.cpp, строка 97](../source/scene/4ab9db6023b70b.html#f13)

Возвращает значение свойства `linear_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1055818d01250d"></a>

### `set_angular_damp_space_override_mode(space_override_mode: enum::Area2D.SpaceOverride) → void`

[area_2d.cpp, строка 101](../source/scene/4ab9db6023b70b.html#f14)

Записывает значение свойства `angular_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31b404eea018d7"></a>

### `get_angular_damp_space_override_mode() → enum::Area2D.SpaceOverride`

[area_2d.cpp, строка 106](../source/scene/4ab9db6023b70b.html#f15)

Возвращает значение свойства `angular_damp_space_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ad2deea260c157"></a>

### `set_linear_damp(linear_damp: float) → void`

[area_2d.cpp, строка 110](../source/scene/4ab9db6023b70b.html#f16)

Записывает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f1942c6adcecc"></a>

### `get_linear_damp() → float`

[area_2d.cpp, строка 115](../source/scene/4ab9db6023b70b.html#f17)

Возвращает значение свойства `linear_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0da76c7fb48022"></a>

### `set_angular_damp(angular_damp: float) → void`

[area_2d.cpp, строка 119](../source/scene/4ab9db6023b70b.html#f18)

Записывает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98acccaaebd58b"></a>

### `get_angular_damp() → float`

[area_2d.cpp, строка 124](../source/scene/4ab9db6023b70b.html#f19)

Возвращает значение свойства `angular_damp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-172171612e160f"></a>

### `set_priority(priority: int) → void`

[area_2d.cpp, строка 128](../source/scene/4ab9db6023b70b.html#f20)

Записывает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f43bedd46ae6db"></a>

### `get_priority() → int`

[area_2d.cpp, строка 133](../source/scene/4ab9db6023b70b.html#f21)

Возвращает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2558f59b6eb6b3"></a>

### `set_monitoring(enable: bool) → void`

[area_2d.cpp, строка 425](../source/scene/4ab9db6023b70b.html#f30)

Записывает значение свойства `monitoring`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55a18b329604ba"></a>

### `is_monitoring() → bool`

[area_2d.cpp, строка 443](../source/scene/4ab9db6023b70b.html#f31)

Возвращает значение свойства `monitoring`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f64b79c0adb6c0"></a>

### `set_monitorable(enable: bool) → void`

[area_2d.cpp, строка 447](../source/scene/4ab9db6023b70b.html#f32)

Записывает значение свойства `monitorable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-84768b2e28e654"></a>

### `is_monitorable() → bool`

[area_2d.cpp, строка 459](../source/scene/4ab9db6023b70b.html#f33)

Возвращает значение свойства `monitorable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0063025eccbb6e"></a>

### `set_audio_bus_name(name: StringName) → void`

[area_2d.cpp, строка 533](../source/scene/4ab9db6023b70b.html#f42)

Записывает значение свойства `audio_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-735af4c7afd8e7"></a>

### `get_audio_bus_name() → StringName`

[area_2d.cpp, строка 537](../source/scene/4ab9db6023b70b.html#f43)

Возвращает значение свойства `audio_bus_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94f065f0eb7b93"></a>

### `set_audio_bus_override(enable: bool) → void`

[area_2d.cpp, строка 525](../source/scene/4ab9db6023b70b.html#f40)

Записывает значение свойства `audio_bus_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13c3c23a7dfe73"></a>

### `is_overriding_audio_bus() → bool`

[area_2d.cpp, строка 529](../source/scene/4ab9db6023b70b.html#f41)

Возвращает значение свойства `audio_bus_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/area_2d.cpp](../source/scene/4ab9db6023b70b.html)
