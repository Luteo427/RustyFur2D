# NavigationObstacle2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationObstacle2D.xml)

Двумерное препятствие, используемое для воздействия на запекание навигационной сетки или ограничения скорости агентов, управляемых для избегания.

Для корректной работы препятствия необходимо определить навигационную карту и контур `vertices`. Контуры не могут пересекаться или накладываться друг на друга.
Препятствия могут быть включены в процесс запекания навигационной сетки, если включен `affect_navigation_mesh`. Они не добавляют проходимую геометрию, вместо этого их роль заключается в отбрасывании другой исходной геометрии внутри формы. Это можно использовать для предотвращения появления навигационной сетки в нежелательных местах. Если включен `carve_navigation_mesh`, запеченная форма не будет зависеть от смещений запекания навигационной сетки, например радиуса агента.
С `Avoidance_enabled` препятствие может ограничивать скорости избегания с использованием агентов. Если вершины препятствия закручены по часовой стрелке, агенты избегания будут выталкиваться в препятствие, в противном случае агенты избегания будут выталкиваться из препятствия. Препятствия, использующие вершины и уклонение, могут перемещаться в новое положение, но их не следует перемещать в каждом кадре, поскольку каждое изменение требует перестройки карты уклонения.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationObstacles](../manual/tutorials/navigation/navigation_using_navigationobstacles.html)

## Методы

<a id="entry-ef7292bb25fb93"></a>

### `get_avoidance_layer_value(layer_number: int) → bool`

[navigation_obstacle_2d.cpp, строка 290](../source/scene/c6981fc9f559f9.html#f11)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_obstacle_2d.cpp, строка 242](../source/scene/c6981fc9f559f9.html#f6)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты для этого узла NavigationObstacle. Эта функция всегда возвращает набор карт на узле NavigationObstacle, а не карту абстрактного препятствия на NavigationServer. Если карта препятствий изменяется напрямую с помощью API NavigationServer, узел NavigationObstacle не будет знать об изменении карты. Используйте `set_navigation_map`, чтобы изменить навигационную карту для NavigationObstacle, а также обновить препятствие на NavigationServer.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_obstacle_2d.h, строка 81](../source/scene/9018a321e3ad9b.html#f0)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого препятствия на [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-f2d9c2560dc2bb"></a>

### `set_avoidance_layer_value(layer_number: int, value: bool) → void`

[navigation_obstacle_2d.cpp, строка 278](../source/scene/c6981fc9f559f9.html#f10)

На основе `value` включает или отключает указанный слой в битовой маске `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_obstacle_2d.cpp, строка 234](../source/scene/c6981fc9f559f9.html#f5)

Устанавливает [RID](type-RID.md) навигационной карты, которую должен использовать этот узел NavigationObstacle, а также обновляет `obstacle` на NavigationServer.

## Свойства

<a id="entry-423c53bccb80bd"></a>

### `affect_navigation_mesh`

Тип `bool` · Запись `set_affect_navigation_mesh` · Чтение `get_affect_navigation_mesh` · По умолчанию `false`

Если включено и проанализировано в процессе запекания навигационной сетки, препятствие отбросит исходную геометрию внутри его определенной формы `vertices`.

<a id="entry-7819797092d45b"></a>

### `avoidance_enabled`

Тип `bool` · Запись `set_avoidance_enabled` · Чтение `get_avoidance_enabled` · По умолчанию `true`

Если `true`, препятствие влияет на избегание с помощью агентов.

<a id="entry-fcbcc62583aaca"></a>

### `avoidance_layers`

Тип `int` · Запись `set_avoidance_layers` · Чтение `get_avoidance_layers` · По умолчанию `1`

Битовое поле, определяющее слои избегания для этого препятствия. Агенты с соответствующим битом в маске избегания будут избегать этого препятствия.

<a id="entry-7f1131cb933604"></a>

### `carve_navigation_mesh`

Тип `bool` · Запись `set_carve_navigation_mesh` · Чтение `get_carve_navigation_mesh` · По умолчанию `false`

Если включено, вершины препятствий будут вырезаны в запеченной навигационной сетке с формой, не затронутой дополнительными смещениями (например, радиусом агента).
На нее по-прежнему будет влиять дальнейшая постобработка процесса запекания, например упрощение ребер и полигонов.
Требуется включение `affect_navigation_mesh`.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.0`

Устанавливает радиус обхода препятствия.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector2` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector2(0, 0)`

Устанавливает желаемую скорость для препятствия, чтобы другие агенты могли лучше предсказать препятствие, если оно перемещается со скоростью регулярно (каждый кадр) вместо того, чтобы деформироваться в новое положение. Влияет только на избегание для препятствий `radius`. Ничего не делает для статических вершин препятствий.

<a id="entry-3a27f51ccbe613"></a>

### `vertices`

Тип `PackedVector2Array` · Запись `set_vertices` · Чтение `get_vertices` · По умолчанию `PackedVector2Array()`

Контурные вершины препятствия. Если вершины закручены по часовой стрелке, агенты будут вдавлены препятствием, в противном случае они будут вытолкнуты. Контуры не могут пересекаться или накладываться друг на друга. Если вершины, использующие препятствие, деформируются в новое положение, агенты не могут предсказать это движение и могут оказаться в ловушке внутри препятствия.

## Дополнительные методы в дампе Windows

<a id="entry-6aa7651ce1e698"></a>

### `set_avoidance_enabled(enabled: bool) → void`

[navigation_obstacle_2d.cpp, строка 296](../source/scene/c6981fc9f559f9.html#f12)

Записывает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4c7d41cacbe6b"></a>

### `get_avoidance_enabled() → bool`

[navigation_obstacle_2d.cpp, строка 308](../source/scene/c6981fc9f559f9.html#f13)

Возвращает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[navigation_obstacle_2d.cpp, строка 251](../source/scene/c6981fc9f559f9.html#f7)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[navigation_obstacle_2d.h, строка 90](../source/scene/9018a321e3ad9b.html#f1)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-345e601e19d895"></a>

### `set_velocity(velocity: Vector2) → void`

[navigation_obstacle_2d.cpp, строка 312](../source/scene/c6981fc9f559f9.html#f14)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea966c76acefe9"></a>

### `get_velocity() → Vector2`

[navigation_obstacle_2d.h, строка 108](../source/scene/9018a321e3ad9b.html#f5)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba06713de97985"></a>

### `set_vertices(vertices: PackedVector2Array) → void`

[navigation_obstacle_2d.cpp, строка 221](../source/scene/c6981fc9f559f9.html#f4)

Записывает значение свойства `vertices`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d66d0f52cf3ed7"></a>

### `get_vertices() → PackedVector2Array`

[navigation_obstacle_2d.h, строка 93](../source/scene/9018a321e3ad9b.html#f2)

Возвращает значение свойства `vertices`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-adfffdcedb15b0"></a>

### `set_avoidance_layers(layers: int) → void`

[navigation_obstacle_2d.cpp, строка 266](../source/scene/c6981fc9f559f9.html#f8)

Записывает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2184cb94ae03f1"></a>

### `get_avoidance_layers() → int`

[navigation_obstacle_2d.cpp, строка 274](../source/scene/c6981fc9f559f9.html#f9)

Возвращает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44892fa4353fde"></a>

### `set_affect_navigation_mesh(enabled: bool) → void`

[navigation_obstacle_2d.cpp, строка 317](../source/scene/c6981fc9f559f9.html#f15)

Записывает значение свойства `affect_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ae95d1e211e21"></a>

### `get_affect_navigation_mesh() → bool`

[navigation_obstacle_2d.cpp, строка 321](../source/scene/c6981fc9f559f9.html#f16)

Возвращает значение свойства `affect_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ed0152f207c9ba"></a>

### `set_carve_navigation_mesh(enabled: bool) → void`

[navigation_obstacle_2d.cpp, строка 325](../source/scene/c6981fc9f559f9.html#f17)

Записывает значение свойства `carve_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-58b537ffe6b355"></a>

### `get_carve_navigation_mesh() → bool`

[navigation_obstacle_2d.cpp, строка 329](../source/scene/c6981fc9f559f9.html#f18)

Возвращает значение свойства `carve_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/navigation/navigation_obstacle_2d.cpp](../source/scene/c6981fc9f559f9.html)
- [scene/2d/navigation/navigation_obstacle_2d.h](../source/scene/9018a321e3ad9b.html)
