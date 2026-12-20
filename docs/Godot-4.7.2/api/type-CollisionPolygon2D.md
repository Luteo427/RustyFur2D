# CollisionPolygon2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionPolygon2D.xml)

Узел, который придает многоугольную форму родительскому объекту [CollisionObject2D](type-CollisionObject2D.md).

Узел, который задает форму многоугольника для родительского объекта [CollisionObject2D](type-CollisionObject2D.md) и позволяет его редактировать. Многоугольник может быть вогнутым или выпуклым. Это может придать форму обнаружения объекту [Area2D](type-Area2D.md), превратить объект [PhysicsBody2D](type-PhysicsBody2D.md) в твердый объект или придать объекту [StaticBody2D](type-StaticBody2D.md) форму полого объекта.
**Предупреждение:** Объект [CollisionPolygon2D](type-CollisionPolygon2D.md) с неравномерным масштабированием, скорее всего, будет вести себя не так, как ожидается. Убедитесь, что его масштаб одинаков по всем осям, и вместо этого отрегулируйте его многоугольник.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-5e12ad50558ac0"></a>

### `build_mode`

Тип `int` · Запись `set_build_mode` · Чтение `get_build_mode` · Перечисление `CollisionPolygon2D.BuildMode` · По умолчанию `0`

Режим построения столкновений.

<a id="entry-a218a0afde8182"></a>

### `disabled`

Тип `bool` · Запись `set_disabled` · Чтение `is_disabled` · По умолчанию `false` · keywords `enabled`

Если `true`, столкновения не будут обнаружены. Это свойство следует изменить с помощью `Object.set_deferred`.

<a id="entry-42aab37e900d52"></a>

### `one_way_collision`

Тип `bool` · Запись `set_one_way_collision` · Чтение `is_one_way_collision_enabled` · По умолчанию `false`

Если `true`, то с другими объектами будут сталкиваться только ребра, обращенные вверх относительно вращения [CollisionPolygon2D](type-CollisionPolygon2D.md).
**Примечание:** Это свойство не действует, если этот [CollisionPolygon2D](type-CollisionPolygon2D.md) является дочерним узлом узла [Area2D](type-Area2D.md).
**Примечание:** Направление одностороннего столкновения можно настроить, установив `one_way_collision_direction`.

<a id="entry-70c9e813d2acbd"></a>

### `one_way_collision_direction`

Тип `Vector2` · Запись `set_one_way_collision_direction` · Чтение `get_one_way_collision_direction` · По умолчанию `Vector2(0, 1)`

Направление, используемое при одностороннем столкновении.

<a id="entry-9ff3670ec8d37c"></a>

### `one_way_collision_margin`

Тип `float` · Запись `set_one_way_collision_margin` · Чтение `get_one_way_collision_margin` · По умолчанию `1.0`

Поле, используемое для одностороннего столкновения (в пикселях). Более высокие значения сделают форму толще и будут лучше работать для коллайдеров, которые входят в полигон на высокой скорости.

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array()`

Список вершин полигона. Каждая точка будет соединена со следующей, а последняя точка будет соединена с первой.
**Примечание:** Возвращаемые вершины находятся в локальном координатном пространстве заданного [CollisionPolygon2D](type-CollisionPolygon2D.md).

## Константы и перечисления

<a id="entry-bf77eb58ff24a6"></a>

### `BUILD_SOLIDS`

Значение `0` · Перечисление `BuildMode`

Столкновения будут включать полигон и его содержащуюся область. В этом режиме узел имеет тот же эффект, что и несколько узлов [ConvexPolygonShape2D](type-ConvexPolygonShape2D.md), по одному для каждой выпуклой формы в выпуклом разложении полигона (но без накладных расходов нескольких узлов).

<a id="entry-01c03be2a26a09"></a>

### `BUILD_SEGMENTS`

Значение `1` · Перечисление `BuildMode`

Столкновения будут включать только края полигона. В этом режиме узел имеет тот же эффект, что и один [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md), состоящий из сегментов, с ограничением, что каждый сегмент (после первого) начинается там, где заканчивается предыдущий, а последний заканчивается там, где начинается первый (образуя замкнутый, но полый полигон).

## Дополнительные методы в дампе Windows

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[collision_polygon_2d.cpp, строка 176](../source/scene/0e38444d7e79ca.html#f4)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[collision_polygon_2d.cpp, строка 203](../source/scene/0e38444d7e79ca.html#f5)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1c09ce49f7ddd6"></a>

### `set_build_mode(build_mode: enum::CollisionPolygon2D.BuildMode) → void`

[collision_polygon_2d.cpp, строка 207](../source/scene/0e38444d7e79ca.html#f6)

Записывает значение свойства `build_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bbedc1afbf6ba"></a>

### `get_build_mode() → enum::CollisionPolygon2D.BuildMode`

[collision_polygon_2d.cpp, строка 218](../source/scene/0e38444d7e79ca.html#f7)

Возвращает значение свойства `build_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-492fc9850a60ff"></a>

### `set_disabled(disabled: bool) → void`

[collision_polygon_2d.cpp, строка 263](../source/scene/0e38444d7e79ca.html#f12)

Записывает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dc6c846019ff8"></a>

### `is_disabled() → bool`

[collision_polygon_2d.cpp, строка 271](../source/scene/0e38444d7e79ca.html#f13)

Возвращает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb20969e1b86a6"></a>

### `set_one_way_collision(enabled: bool) → void`

[collision_polygon_2d.cpp, строка 275](../source/scene/0e38444d7e79ca.html#f14)

Записывает значение свойства `one_way_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5c2783d113c6a"></a>

### `is_one_way_collision_enabled() → bool`

[collision_polygon_2d.cpp, строка 284](../source/scene/0e38444d7e79ca.html#f15)

Возвращает значение свойства `one_way_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-810fa7b4e77f53"></a>

### `set_one_way_collision_margin(margin: float) → void`

[collision_polygon_2d.cpp, строка 288](../source/scene/0e38444d7e79ca.html#f16)

Записывает значение свойства `one_way_collision_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ecfc1c9264f98c"></a>

### `get_one_way_collision_margin() → float`

[collision_polygon_2d.cpp, строка 295](../source/scene/0e38444d7e79ca.html#f17)

Возвращает значение свойства `one_way_collision_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecd7462b256506"></a>

### `set_one_way_collision_direction(direction: Vector2) → void`

[collision_polygon_2d.cpp, строка 299](../source/scene/0e38444d7e79ca.html#f18)

Записывает значение свойства `one_way_collision_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f7c78ab3ace3a"></a>

### `get_one_way_collision_direction() → Vector2`

[collision_polygon_2d.cpp, строка 311](../source/scene/0e38444d7e79ca.html#f19)

Возвращает значение свойства `one_way_collision_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/collision_polygon_2d.cpp](../source/scene/0e38444d7e79ca.html)
