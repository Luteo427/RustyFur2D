# CollisionPolygon3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionPolygon3D.xml)

Узел, который придает утолщенную форму многоугольника (призму) родительскому объекту [CollisionObject3D](type-CollisionObject3D.md).

Узел, который предоставляет родительскому объекту [CollisionObject3D](type-CollisionObject3D.md) утолщенную многоугольную форму (призму) и позволяет ее редактировать. Многоугольник может быть вогнутым или выпуклым. Это может придать форму обнаружения объекту [Area3D](type-Area3D.md) или превратить объект [PhysicsBody3D](type-PhysicsBody3D.md) в твердый объект.
**Предупреждение:** Объект [CollisionShape3D](type-CollisionShape3D.md) с неравномерным масштабированием, скорее всего, будет вести себя не так, как ожидается. Убедитесь, что его масштаб одинаков по всем осям, и вместо этого отрегулируйте ресурс формы.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-44a05066096f2a"></a>

### `debug_color`

Тип `Color` · Запись `set_debug_color` · Чтение `get_debug_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет формы столкновения, отображаемый в редакторе или в запущенном проекте, если **Отладка > Видимые формы столкновения** отмечены в верхней части редактора.
**Примечание:** Значение по умолчанию — `ProjectSettings.debug/shapes/collision/shape_color`. Значение `Color(0, 0, 0, 0)`, задокументированное здесь, является заполнителем, а не фактическим цветом отладки по умолчанию.

<a id="entry-583ec33121bde0"></a>

### `debug_fill`

Тип `bool` · Запись `set_enable_debug_fill` · Чтение `get_enable_debug_fill` · По умолчанию `true`

Если `true`, при отображении фигуры в дополнение к ее каркасу будет отображаться сплошной цвет заливки.

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `float` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `1.0`

Длина, на которую распространяется полученное столкновение в любом направлении, перпендикулярном его двумерному многоугольнику.

<a id="entry-a218a0afde8182"></a>

### `disabled`

Тип `bool` · Запись `set_disabled` · Чтение `is_disabled` · По умолчанию `false` · keywords `enabled`

Если `true`, столкновения не произойдет. Это свойство следует изменить с помощью `Object.set_deferred`.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `float` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `0.04`

Поле столкновения для сгенерированного [Shape3D](type-Shape3D.md). См. `Shape3D.margin` для получения более подробной информации.

<a id="entry-dd66cfd567ea58"></a>

### `polygon`

Тип `PackedVector2Array` · Запись `set_polygon` · Чтение `get_polygon` · По умолчанию `PackedVector2Array()`

Массив вершин, определяющих 2D-полигон в локальной плоскости XY.

## Дополнительные методы в дампе Windows

<a id="entry-cfb13ccb39a5ce"></a>

### `set_depth(depth: float) → void`

[collision_polygon_3d.cpp, строка 141](../source/scene/4669531412fd67.html#f6)

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d897ae4e14dcba"></a>

### `get_depth() → float`

[collision_polygon_3d.cpp, строка 147](../source/scene/4669531412fd67.html#f7)

Возвращает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53e37e21899886"></a>

### `set_polygon(polygon: PackedVector2Array) → void`

[collision_polygon_3d.cpp, строка 124](../source/scene/4669531412fd67.html#f3)

Записывает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-903384ed5b42fd"></a>

### `get_polygon() → PackedVector2Array`

[collision_polygon_3d.cpp, строка 133](../source/scene/4669531412fd67.html#f4)

Возвращает значение свойства `polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-492fc9850a60ff"></a>

### `set_disabled(disabled: bool) → void`

[collision_polygon_3d.cpp, строка 151](../source/scene/4669531412fd67.html#f8)

Записывает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dc6c846019ff8"></a>

### `is_disabled() → bool`

[collision_polygon_3d.cpp, строка 160](../source/scene/4669531412fd67.html#f9)

Возвращает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8c6a7985d77c7"></a>

### `set_debug_color(color: Color) → void`

[collision_polygon_3d.cpp, строка 169](../source/scene/4669531412fd67.html#f11)

Записывает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adced7c431bbbf"></a>

### `get_debug_color() → Color`

[collision_polygon_3d.cpp, строка 179](../source/scene/4669531412fd67.html#f12)

Возвращает значение свойства `debug_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c2cf11b49615ac"></a>

### `set_enable_debug_fill(enable: bool) → void`

Записывает значение свойства `debug_fill`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c4b4ebbb8858d"></a>

### `get_enable_debug_fill() → bool`

Возвращает значение свойства `debug_fill`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bbb6d8c155689a"></a>

### `set_margin(margin: float) → void`

[collision_polygon_3d.cpp, строка 230](../source/scene/4669531412fd67.html#f19)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a59357d94accb7"></a>

### `get_margin() → float`

[collision_polygon_3d.cpp, строка 226](../source/scene/4669531412fd67.html#f18)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/collision_polygon_3d.cpp](../source/scene/4669531412fd67.html)
