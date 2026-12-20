# NavigationRegion2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationRegion2D.xml)

Проходимая 2D-область, которую [NavigationAgent2D](type-NavigationAgent2D.md) может использовать для поиска пути.

Проходимая 2D-область на основе [NavigationPolygon](type-NavigationPolygon.md), которую [NavigationAgent2D](type-NavigationAgent2D.md)s может использовать для поиска пути.
Два региона могут быть соединены друг с другом, если они имеют общее ребро. Вы можете установить минимальное расстояние между двумя вершинами, необходимое для соединения двух ребер, с помощью `NavigationServer2D.map_set_edge_connection_margin`.
**Примечание:** Перекрытие навигационных полигонов двух регионов недостаточно для соединения двух регионов. Они должны иметь общее ребро.
Стоимость поиска пути при входе в регион из другого региона можно контролировать с помощью значения `enter_cost`.
**Примечание:** Это значение не добавляется к стоимости пути, если начальная позиция уже находится внутри этого региона.
Стоимость поиска пути при перемещении на расстояние внутри этого региона можно контролировать с помощью множителя `travel_cost`.
**Примечание:** Этот узел кэширует изменения своих свойств, поэтому если вы вносите изменения в базовый регион [RID](type-RID.md) в [NavigationServer2D](type-NavigationServer2D.md), они не будут отражены в свойствах этого узла.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationRegions](../manual/tutorials/navigation/navigation_using_navigationregions.html)

## Методы

<a id="entry-d5482e65b6b561"></a>

### `bake_navigation_polygon(on_thread: bool = true) → void`

[navigation_region_2d.cpp, строка 237](../source/scene/2406ff4e1c4a02.html#f21)

Запекает [NavigationPolygon](type-NavigationPolygon.md). Если `on_thread` установлен в `true` (по умолчанию), запекание выполняется в отдельном потоке.

<a id="entry-099404434eb1e3"></a>

### `get_bounds() → Rect2`

[navigation_region_2d.h, строка 118](../source/scene/5a32e6e0e6086f.html#f0)

Модификаторы `const`

Возвращает выровненный по осям прямоугольник для преобразованной навигационной сетки региона.

<a id="entry-cfa6a03e0ddb90"></a>

### `get_navigation_layer_value(layer_number: int) → bool`

[navigation_region_2d.cpp, строка 109](../source/scene/2406ff4e1c4a02.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_region_2d.cpp, строка 228](../source/scene/2406ff4e1c4a02.html#f20)

Модификаторы `const`

Возвращает текущую навигационную карту [RID](type-RID.md), используемую в этом регионе.

<a id="entry-18df19b2f642f2"></a>

### `get_region_rid() → RID`

[navigation_region_2d.cpp, строка 146](../source/scene/2406ff4e1c4a02.html#f13)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого региона на [NavigationServer2D](type-NavigationServer2D.md).

**deprecated** Вместо этого используйте `get_rid`.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_region_2d.cpp, строка 42](../source/scene/2406ff4e1c4a02.html#f0)

Модификаторы `const`

Возвращает [RID](type-RID.md) этого региона на [NavigationServer2D](type-NavigationServer2D.md). В сочетании с `NavigationServer2D.map_get_closest_point_owner` может использоваться для определения [NavigationRegion2D](type-NavigationRegion2D.md), ближайшего к точке на объединенной навигационной карте.

<a id="entry-23d8f4c72bb82c"></a>

### `is_baking() → bool`

[navigation_region_2d.cpp, строка 262](../source/scene/2406ff4e1c4a02.html#f23)

Модификаторы `const`

Возвращает `true`, когда [NavigationPolygon](type-NavigationPolygon.md) запекается в фоновом потоке.

<a id="entry-2e28b7983b1248"></a>

### `set_navigation_layer_value(layer_number: int, value: bool) → void`

[navigation_region_2d.cpp, строка 94](../source/scene/2406ff4e1c4a02.html#f7)

На основе `value` включает или отключает указанный слой в битовой маске `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_region_2d.cpp, строка 218](../source/scene/2406ff4e1c4a02.html#f19)

Устанавливает [RID](type-RID.md) навигационной карты, которую должен использовать этот регион. По умолчанию регион автоматически присоединится к навигационной карте по умолчанию [World2D](type-World2D.md), поэтому эта функция требуется только для переопределения карты по умолчанию.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Определяет, включен или отключен [NavigationRegion2D](type-NavigationRegion2D.md).

<a id="entry-4d0e140425161d"></a>

### `enter_cost`

Тип `float` · Запись `set_enter_cost` · Чтение `get_enter_cost` · По умолчанию `0.0`

Когда поиск пути входит в навигационную сетку этого региона из навигационной сетки другого региона, значение `enter_cost` добавляется к расстоянию пути для определения кратчайшего пути.

<a id="entry-b034d4d78d1344"></a>

### `navigation_layers`

Тип `int` · Запись `set_navigation_layers` · Чтение `get_navigation_layers` · По умолчанию `1`

Битовое поле, определяющее все навигационные слои, к которым принадлежит регион. Эти навигационные слои можно проверить при запросе пути с помощью `NavigationServer2D.map_get_path`.

<a id="entry-80342adf8d971b"></a>

### `navigation_polygon`

Тип `NavigationPolygon` · Запись `set_navigation_polygon` · Чтение `get_navigation_polygon`

Ресурс [NavigationPolygon](type-NavigationPolygon.md) для использования.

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

Выдается после завершения операции запекания навигационного полигона.

<a id="entry-07674dba47d92e"></a>

### `navigation_polygon_changed()`

Выдается при замене используемого навигационного полигона или при внесении изменений во внутренние компоненты текущего навигационного полигона.

## Дополнительные методы в дампе Windows

<a id="entry-b8ef9b7c4dd292"></a>

### `set_navigation_polygon(navigation_polygon: NavigationPolygon) → void`

[navigation_region_2d.cpp, строка 200](../source/scene/2406ff4e1c4a02.html#f17)

Записывает значение свойства `navigation_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-575d5bf98c29b9"></a>

### `get_navigation_polygon() → NavigationPolygon`

[navigation_region_2d.cpp, строка 214](../source/scene/2406ff4e1c4a02.html#f18)

Возвращает значение свойства `navigation_polygon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[navigation_region_2d.cpp, строка 46](../source/scene/2406ff4e1c4a02.html#f1)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[navigation_region_2d.cpp, строка 62](../source/scene/2406ff4e1c4a02.html#f2)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7b597f9efef4a5"></a>

### `set_use_edge_connections(enabled: bool) → void`

[navigation_region_2d.cpp, строка 66](../source/scene/2406ff4e1c4a02.html#f3)

Записывает значение свойства `use_edge_connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a5fa7b7ff25fe"></a>

### `get_use_edge_connections() → bool`

[navigation_region_2d.cpp, строка 76](../source/scene/2406ff4e1c4a02.html#f4)

Возвращает значение свойства `use_edge_connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-796d851f76938d"></a>

### `set_navigation_layers(navigation_layers: int) → void`

[navigation_region_2d.cpp, строка 80](../source/scene/2406ff4e1c4a02.html#f5)

Записывает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc8a7bd0b73049"></a>

### `get_navigation_layers() → int`

[navigation_region_2d.cpp, строка 90](../source/scene/2406ff4e1c4a02.html#f6)

Возвращает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-588d001f402ba6"></a>

### `set_enter_cost(enter_cost: float) → void`

[navigation_region_2d.cpp, строка 116](../source/scene/2406ff4e1c4a02.html#f9)

Записывает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb6be5ee2cf475"></a>

### `get_enter_cost() → float`

[navigation_region_2d.cpp, строка 127](../source/scene/2406ff4e1c4a02.html#f10)

Возвращает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc7f33b3f31c21"></a>

### `set_travel_cost(travel_cost: float) → void`

[navigation_region_2d.cpp, строка 131](../source/scene/2406ff4e1c4a02.html#f11)

Записывает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c678a77692d9a3"></a>

### `get_travel_cost() → float`

[navigation_region_2d.cpp, строка 142](../source/scene/2406ff4e1c4a02.html#f12)

Возвращает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/navigation/navigation_region_2d.cpp](../source/scene/2406ff4e1c4a02.html)
- [scene/2d/navigation/navigation_region_2d.h](../source/scene/5a32e6e0e6086f.html)
