# NavigationObstacle3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationObstacle3D.xml)

Трехмерное препятствие, используемое для воздействия на запекание навигационной сетки или ограничения скорости агентов, управляемых для избегания.

Для корректной работы препятствию необходимо определить навигационную карту и контур `vertices`. Контуры не могут пересекаться или накладываться друг на друга и ограничены проекцией плоскости. Это означает, что ось Y вершин игнорируется, вместо этого для размещения используется глобальная позиция препятствия по оси Y. Спроецированная форма выдавливается высотой препятствия вдоль оси Y.
Препятствия могут быть включены в процесс запекания навигационной сетки, когда включен `affect_navigation_mesh`. Они не добавляют проходимую геометрию, вместо этого их роль заключается в отбрасывании другой исходной геометрии внутри формы. Это можно использовать для предотвращения появления навигационной сетки в нежелательных местах, например, внутри "сплошной" геометрии или поверх нее. Если включен `carve_navigation_mesh`, запеченная форма не будет затронута смещениями запекания навигационной сетки, например, радиусом агента.
С `avoidance_enabled` препятствие может ограничивать скорости избегания агентов избегания. Если вершины препятствия закручены по часовой стрелке, агенты избегания будут вдавленны препятствием, в противном случае агенты избегания будут вытолкнуты. Препятствия, использующие вершины и избегание, могут деформироваться в новое положение, но не должны перемещаться в каждом кадре, поскольку каждое изменение требует перестройки карты избегания.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationObstacles](../manual/tutorials/navigation/navigation_using_navigationobstacles.html)

## Методы

<a id="entry-ef7292bb25fb93"></a>

### `get_avoidance_layer_value(layer_number: int) → bool`

[navigation_obstacle_3d.cpp, строка 367](../source/scene/d7cf3e485f1e76.html#f12)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_obstacle_3d.cpp, строка 303](../source/scene/d7cf3e485f1e76.html#f6)

Модификаторы `const`

Возвращает [RID](type-RID.md) навигационной карты для этого узла NavigationObstacle. Эта функция всегда возвращает набор карт на узле NavigationObstacle, а не карту абстрактного препятствия на NavigationServer. Если карта препятствий изменяется напрямую с помощью API NavigationServer, узел NavigationObstacle не будет знать об изменении карты. Используйте `set_navigation_map`, чтобы изменить навигационную карту для NavigationObstacle, а также обновить препятствие на NavigationServer.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_obstacle_3d.h, строка 87](../source/scene/487a58462a6fd4.html#f0)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого препятствия на [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-f2d9c2560dc2bb"></a>

### `set_avoidance_layer_value(layer_number: int, value: bool) → void`

[navigation_obstacle_3d.cpp, строка 355](../source/scene/d7cf3e485f1e76.html#f11)

На основе `value` включает или отключает указанный слой в битовой маске `avoidance_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_obstacle_3d.cpp, строка 295](../source/scene/d7cf3e485f1e76.html#f5)

Устанавливает [RID](type-RID.md) навигационной карты, которую должен использовать этот узел NavigationObstacle, а также обновляет `obstacle` на NavigationServer.

## Свойства

<a id="entry-423c53bccb80bd"></a>

### `affect_navigation_mesh`

Тип `bool` · Запись `set_affect_navigation_mesh` · Чтение `get_affect_navigation_mesh` · По умолчанию `false`

Если включено и проанализировано в процессе запекания навигационной сетки, препятствие отбросит исходную геометрию внутри его `vertices` и `height`, определенных в форме.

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

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `1.0`

Устанавливает высоту препятствия, используемую при 2D-избегании. 2D-избегание с использованием игнорирования агентом препятствий, которые находятся ниже или выше него.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.0`

Устанавливает радиус обхода препятствия.

<a id="entry-076a615b3a9037"></a>

### `use_3d_avoidance`

Тип `bool` · Запись `set_use_3d_avoidance` · Чтение `get_use_3d_avoidance` · По умолчанию `false`

Если `true`, препятствие влияет на 3D-избегание с использованием агентов с препятствием `radius`.
Если `false`, препятствие влияет на 2D-избегание с использованием агентов как с препятствием `vertices`, так и с препятствием `radius`.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector3` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector3(0, 0, 0)`

Устанавливает желаемую скорость для препятствия, чтобы другие агенты могли лучше предсказать препятствие, если оно перемещается со скоростью регулярно (каждый кадр) вместо того, чтобы деформироваться в новое положение. Влияет только на избегание для препятствий `radius`. Ничего не делает для статических вершин препятствий.

<a id="entry-3a27f51ccbe613"></a>

### `vertices`

Тип `PackedVector3Array` · Запись `set_vertices` · Чтение `get_vertices` · По умолчанию `PackedVector3Array()`

Контурные вершины препятствия. Если вершины закручены по часовой стрелке, агенты будут вдавлены препятствием, в противном случае они будут вытолкнуты. Контуры не могут пересекаться или накладываться друг на друга. Если вершины, использующие препятствие, деформируются в новое положение, агенты не могут предсказать это движение и могут оказаться в ловушке внутри препятствия.

## Дополнительные методы в дампе Windows

<a id="entry-6aa7651ce1e698"></a>

### `set_avoidance_enabled(enabled: bool) → void`

[navigation_obstacle_3d.cpp, строка 373](../source/scene/d7cf3e485f1e76.html#f13)

Записывает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c4c7d41cacbe6b"></a>

### `get_avoidance_enabled() → bool`

[navigation_obstacle_3d.cpp, строка 382](../source/scene/d7cf3e485f1e76.html#f14)

Возвращает значение свойства `avoidance_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[navigation_obstacle_3d.cpp, строка 312](../source/scene/d7cf3e485f1e76.html#f7)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[navigation_obstacle_3d.h, строка 96](../source/scene/487a58462a6fd4.html#f1)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[navigation_obstacle_3d.cpp, строка 330](../source/scene/d7cf3e485f1e76.html#f8)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[navigation_obstacle_3d.h, строка 99](../source/scene/487a58462a6fd4.html#f2)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8e17f1473b9303"></a>

### `set_velocity(velocity: Vector3) → void`

[navigation_obstacle_3d.cpp, строка 392](../source/scene/d7cf3e485f1e76.html#f16)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b62e50cf8da5ce"></a>

### `get_velocity() → Vector3`

[navigation_obstacle_3d.h, строка 117](../source/scene/487a58462a6fd4.html#f7)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-41fbdc3795e459"></a>

### `set_vertices(vertices: PackedVector3Array) → void`

[navigation_obstacle_3d.cpp, строка 268](../source/scene/d7cf3e485f1e76.html#f4)

Записывает значение свойства `vertices`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4597ee2d03e92f"></a>

### `get_vertices() → PackedVector3Array`

[navigation_obstacle_3d.h, строка 102](../source/scene/487a58462a6fd4.html#f3)

Возвращает значение свойства `vertices`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-adfffdcedb15b0"></a>

### `set_avoidance_layers(layers: int) → void`

[navigation_obstacle_3d.cpp, строка 346](../source/scene/d7cf3e485f1e76.html#f9)

Записывает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2184cb94ae03f1"></a>

### `get_avoidance_layers() → int`

[navigation_obstacle_3d.cpp, строка 351](../source/scene/d7cf3e485f1e76.html#f10)

Возвращает значение свойства `avoidance_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-04ff180699a784"></a>

### `set_use_3d_avoidance(enabled: bool) → void`

[navigation_obstacle_3d.cpp, строка 386](../source/scene/d7cf3e485f1e76.html#f15)

Записывает значение свойства `use_3d_avoidance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77bfdb6a62c6ba"></a>

### `get_use_3d_avoidance() → bool`

[navigation_obstacle_3d.h, строка 114](../source/scene/487a58462a6fd4.html#f6)

Возвращает значение свойства `use_3d_avoidance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44892fa4353fde"></a>

### `set_affect_navigation_mesh(enabled: bool) → void`

[navigation_obstacle_3d.cpp, строка 397](../source/scene/d7cf3e485f1e76.html#f17)

Записывает значение свойства `affect_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ae95d1e211e21"></a>

### `get_affect_navigation_mesh() → bool`

[navigation_obstacle_3d.cpp, строка 401](../source/scene/d7cf3e485f1e76.html#f18)

Возвращает значение свойства `affect_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ed0152f207c9ba"></a>

### `set_carve_navigation_mesh(enabled: bool) → void`

[navigation_obstacle_3d.cpp, строка 405](../source/scene/d7cf3e485f1e76.html#f19)

Записывает значение свойства `carve_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-58b537ffe6b355"></a>

### `get_carve_navigation_mesh() → bool`

[navigation_obstacle_3d.cpp, строка 409](../source/scene/d7cf3e485f1e76.html#f20)

Возвращает значение свойства `carve_navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/navigation/navigation_obstacle_3d.cpp](../source/scene/d7cf3e485f1e76.html)
- [scene/3d/navigation/navigation_obstacle_3d.h](../source/scene/487a58462a6fd4.html)
