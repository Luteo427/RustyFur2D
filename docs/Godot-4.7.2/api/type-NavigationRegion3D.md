# NavigationRegion3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationRegion3D.xml)

Проходимая трехмерная область, которую [NavigationAgent3D](type-NavigationAgent3D.md) может использовать для поиска пути.

Проходимая 3D-область на основе [NavigationMesh](type-NavigationMesh.md), которую [NavigationAgent3D](type-NavigationAgent3D.md)s может использовать для поиска пути.
Две области могут быть соединены друг с другом, если они имеют схожее ребро. Вы можете установить минимальное расстояние между двумя вершинами, необходимое для соединения двух ребер, с помощью `NavigationServer3D.map_set_edge_connection_margin`.
**Примечание:** Перекрытие навигационных сеток двух областей недостаточно для соединения двух областей. Они должны иметь схожее ребро.
Стоимость входа в эту область из другой области можно контролировать с помощью значения `enter_cost`.
**Примечание:** Это значение не добавляется к стоимости пути, если начальная позиция уже находится внутри этой области.
Стоимость перемещения на расстояние внутри этой области можно контролировать с помощью множителя `travel_cost`.
**Примечание:** Этот узел кэширует изменения своих свойств, поэтому если вы вносите изменения в базовую область [RID](type-RID.md) в [NavigationServer3D](type-NavigationServer3D.md), они не будут отражены в свойствах этого узла.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationRegions](../manual/tutorials/navigation/navigation_using_navigationregions.html)

## Методы

<a id="entry-4b02492081dd38"></a>

### `bake_navigation_mesh(on_thread: bool = true) → void`

[navigation_region_3d.cpp, строка 227](../source/scene/be540ed0dc4074.html#f19)

Выпекает [NavigationMesh](type-NavigationMesh.md). Если `on_thread` установлен на `true` (по умолчанию), выпекание выполняется в отдельном потоке. Выпекание в отдельном потоке полезно, поскольку выпекание навигации — недешевая операция. После завершения оно автоматически устанавливает новый [NavigationMesh](type-NavigationMesh.md). Обратите внимание, что выпекание в отдельном потоке может быть очень медленным, если геометрия анализируется из сеток, поскольку асинхронный доступ к каждой сетке подразумевает тяжелую синхронизацию. Также обратите внимание, что выпекание в отдельном потоке автоматически отключается в операционных системах, которые не могут использовать потоки (например, Web с отключенными потоками).

<a id="entry-c2aa2f9eaf059d"></a>

### `get_bounds() → AABB`

[navigation_region_3d.h, строка 114](../source/scene/6ff50641f8f90c.html#f0)

Модификаторы `const`

Возвращает выровненный по осям ограничивающий прямоугольник для преобразованной навигационной сетки региона.

<a id="entry-cfa6a03e0ddb90"></a>

### `get_navigation_layer_value(layer_number: int) → bool`

[navigation_region_3d.cpp, строка 128](../source/scene/be540ed0dc4074.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_region_3d.cpp, строка 218](../source/scene/be540ed0dc4074.html#f18)

Модификаторы `const`

Возвращает текущую навигационную карту [RID](type-RID.md), используемую в этом регионе.

<a id="entry-18df19b2f642f2"></a>

### `get_region_rid() → RID`

[navigation_region_3d.cpp, строка 165](../source/scene/be540ed0dc4074.html#f13)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого региона на [NavigationServer3D](type-NavigationServer3D.md).

**deprecated** Вместо этого используйте `get_rid`.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_region_3d.cpp, строка 41](../source/scene/be540ed0dc4074.html#f0)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого региона на [NavigationServer3D](type-NavigationServer3D.md). В сочетании с `NavigationServer3D.map_get_closest_point_owner` может использоваться для определения [NavigationRegion3D](type-NavigationRegion3D.md), ближайшего к точке на объединенной навигационной карте.

<a id="entry-23d8f4c72bb82c"></a>

### `is_baking() → bool`

[navigation_region_3d.cpp, строка 252](../source/scene/be540ed0dc4074.html#f21)

Модификаторы `const`

Возвращает `true`, когда [NavigationMesh](type-NavigationMesh.md) запекается в фоновом потоке.

<a id="entry-2e28b7983b1248"></a>

### `set_navigation_layer_value(layer_number: int, value: bool) → void`

[navigation_region_3d.cpp, строка 113](../source/scene/be540ed0dc4074.html#f7)

На основе `value` включает или отключает указанный слой в битовой маске `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_region_3d.cpp, строка 208](../source/scene/be540ed0dc4074.html#f17)

Устанавливает [RID](type-RID.md) навигационной карты, которую должен использовать этот регион. По умолчанию регион автоматически присоединится к навигационной карте по умолчанию [World3D](type-World3D.md), поэтому эта функция требуется только для переопределения карты по умолчанию.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Определяет, включен или отключен [NavigationRegion3D](type-NavigationRegion3D.md).

<a id="entry-4d0e140425161d"></a>

### `enter_cost`

Тип `float` · Запись `set_enter_cost` · Чтение `get_enter_cost` · По умолчанию `0.0`

Когда поиск пути входит в навигационную сетку этого региона из навигационной сетки другого региона, значение `enter_cost` добавляется к расстоянию пути для определения кратчайшего пути.

<a id="entry-b034d4d78d1344"></a>

### `navigation_layers`

Тип `int` · Запись `set_navigation_layers` · Чтение `get_navigation_layers` · По умолчанию `1`

Битовое поле, определяющее все навигационные слои, к которым принадлежит регион. Эти навигационные слои можно проверить при запросе пути с помощью `NavigationServer3D.map_get_path`.

<a id="entry-80948546f642e2"></a>

### `navigation_mesh`

Тип `NavigationMesh` · Запись `set_navigation_mesh` · Чтение `get_navigation_mesh`

Ресурс [NavigationMesh](type-NavigationMesh.md) для использования.

<a id="entry-2a8d3a83c0c6cb"></a>

### `travel_cost`

Тип `float` · Запись `set_travel_cost` · Чтение `get_travel_cost` · По умолчанию `1.0`

При поиске пути внутри навигационной сетки этого региона пройденные расстояния умножаются на `travel_cost` для определения кратчайшего пути.

<a id="entry-3faf8cd19e3715"></a>

### `use_edge_connections`

Тип `bool` · Запись `set_use_edge_connections` · Чтение `get_use_edge_connections` · По умолчанию `true`

Если этот параметр включен, навигационная область будет использовать краевые соединения для соединения с другими навигационными областями, находящимися в непосредственной близости от границы краевых соединений навигационной карты.

## Сигналы

<a id="entry-386eb0b30d6bd1"></a>

### `bake_finished()`

Уведомляет о завершении операции запекания навигационной сетки.

<a id="entry-0f3f21e387bde4"></a>

### `navigation_mesh_changed()`

Уведомляет об изменении [NavigationMesh](type-NavigationMesh.md).

## Дополнительные методы в дампе Windows

<a id="entry-05facbb7e97faa"></a>

### `set_navigation_mesh(navigation_mesh: NavigationMesh) → void`

[navigation_region_3d.cpp, строка 190](../source/scene/be540ed0dc4074.html#f15)

Записывает значение свойства `navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5cbeccca9cb851"></a>

### `get_navigation_mesh() → NavigationMesh`

[navigation_region_3d.cpp, строка 204](../source/scene/be540ed0dc4074.html#f16)

Возвращает значение свойства `navigation_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[navigation_region_3d.cpp, строка 45](../source/scene/be540ed0dc4074.html#f1)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[navigation_region_3d.cpp, строка 81](../source/scene/be540ed0dc4074.html#f2)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b597f9efef4a5"></a>

### `set_use_edge_connections(enabled: bool) → void`

[navigation_region_3d.cpp, строка 85](../source/scene/be540ed0dc4074.html#f3)

Записывает значение свойства `use_edge_connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a5fa7b7ff25fe"></a>

### `get_use_edge_connections() → bool`

[navigation_region_3d.cpp, строка 95](../source/scene/be540ed0dc4074.html#f4)

Возвращает значение свойства `use_edge_connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-796d851f76938d"></a>

### `set_navigation_layers(navigation_layers: int) → void`

[navigation_region_3d.cpp, строка 99](../source/scene/be540ed0dc4074.html#f5)

Записывает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc8a7bd0b73049"></a>

### `get_navigation_layers() → int`

[navigation_region_3d.cpp, строка 109](../source/scene/be540ed0dc4074.html#f6)

Возвращает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-588d001f402ba6"></a>

### `set_enter_cost(enter_cost: float) → void`

[navigation_region_3d.cpp, строка 135](../source/scene/be540ed0dc4074.html#f9)

Записывает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb6be5ee2cf475"></a>

### `get_enter_cost() → float`

[navigation_region_3d.cpp, строка 146](../source/scene/be540ed0dc4074.html#f10)

Возвращает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc7f33b3f31c21"></a>

### `set_travel_cost(travel_cost: float) → void`

[navigation_region_3d.cpp, строка 150](../source/scene/be540ed0dc4074.html#f11)

Записывает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c678a77692d9a3"></a>

### `get_travel_cost() → float`

[navigation_region_3d.cpp, строка 161](../source/scene/be540ed0dc4074.html#f12)

Возвращает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/navigation/navigation_region_3d.cpp](../source/scene/be540ed0dc4074.html)
- [scene/3d/navigation/navigation_region_3d.h](../source/scene/6ff50641f8f90c.html)
