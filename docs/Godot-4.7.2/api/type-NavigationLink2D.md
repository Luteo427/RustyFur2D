# NavigationLink2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NavigationLink2D.xml)

Связь между двумя позициями в [NavigationRegion2D](type-NavigationRegion2D.md), между которыми агенты могут быть перенаправлены.

Связь между двумя позициями на [NavigationRegion2D](type-NavigationRegion2D.md), через которые могут быть направлены агенты. Эти позиции могут быть на одном и том же [NavigationRegion2D](type-NavigationRegion2D.md) или на двух разных. Связи полезны для выражения методов навигации, отличных от перемещения по поверхности навигационного полигона, таких как зиплайны, телепорты или разрывы, через которые можно перепрыгивать.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using NavigationLinks](../manual/tutorials/navigation/navigation_using_navigationlinks.html)

## Методы

<a id="entry-2a0284b452acb6"></a>

### `get_global_end_position() → Vector2`

[navigation_link_2d.cpp, строка 303](../source/scene/15fa7b5c33cbaa.html#f19)

Модификаторы `const`

Возвращает `end_position`, который относится к ссылке как к глобальной позиции.

<a id="entry-bd00095122895a"></a>

### `get_global_start_position() → Vector2`

[navigation_link_2d.cpp, строка 287](../source/scene/15fa7b5c33cbaa.html#f17)

Модификаторы `const`

Возвращает `start_position`, которая относится к ссылке как к глобальной позиции.

<a id="entry-cfa6a03e0ddb90"></a>

### `get_navigation_layer_value(layer_number: int) → bool`

[navigation_link_2d.cpp, строка 232](../source/scene/15fa7b5c33cbaa.html#f13)

Модификаторы `const`

Возвращает, включен ли указанный слой битовой маски `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-a53dad11e5eb12"></a>

### `get_navigation_map() → RID`

[navigation_link_2d.cpp, строка 184](../source/scene/15fa7b5c33cbaa.html#f9)

Модификаторы `const`

Возвращает текущую навигационную карту [RID](type-RID.md), используемую этой ссылкой.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[navigation_link_2d.cpp, строка 156](../source/scene/15fa7b5c33cbaa.html#f6)

Модификаторы `const`

Возвращает [RID](type-RID.md) этой ссылки на [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-f65dea53c20600"></a>

### `set_global_end_position(position: Vector2) → void`

[navigation_link_2d.cpp, строка 295](../source/scene/15fa7b5c33cbaa.html#f18)

Устанавливает `end_position` относительно ссылки из глобального `position`.

<a id="entry-8cb8b7f57f80c1"></a>

### `set_global_start_position(position: Vector2) → void`

[navigation_link_2d.cpp, строка 279](../source/scene/15fa7b5c33cbaa.html#f16)

Устанавливает `start_position` относительно ссылки из глобальной `position`.

<a id="entry-2e28b7983b1248"></a>

### `set_navigation_layer_value(layer_number: int, value: bool) → void`

[navigation_link_2d.cpp, строка 217](../source/scene/15fa7b5c33cbaa.html#f12)

На основе `value` включает или отключает указанный слой в битовой маске `navigation_layers`, учитывая `layer_number` от 1 до 32.

<a id="entry-70fdbfc03473fb"></a>

### `set_navigation_map(navigation_map: RID) → void`

[navigation_link_2d.cpp, строка 174](../source/scene/15fa7b5c33cbaa.html#f8)

Устанавливает [RID](type-RID.md) навигационной карты, которую должна использовать эта ссылка. По умолчанию ссылка автоматически присоединится к навигационной карте по умолчанию [World2D](type-World2D.md), поэтому эта функция требуется только для переопределения карты по умолчанию.

## Свойства

<a id="entry-2ba688f6daf442"></a>

### `bidirectional`

Тип `bool` · Запись `set_bidirectional` · Чтение `is_bidirectional` · По умолчанию `true`

Можно ли перемещаться по этой ссылке в обоих направлениях или только от `start_position` до `end_position`.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Активна ли эта ссылка в данный момент. Если `false`, `NavigationServer2D.map_get_path` проигнорирует эту ссылку.

<a id="entry-698d51b1621103"></a>

### `end_position`

Тип `Vector2` · Запись `set_end_position` · Чтение `get_end_position` · По умолчанию `Vector2(0, 0)`

Конечная позиция ссылки.
Эта позиция будет искать ближайший полигон в навигационной сетке для присоединения.
Расстояние, на котором будет искать ссылка, контролируется `NavigationServer2D.map_set_link_connection_radius`.

<a id="entry-4d0e140425161d"></a>

### `enter_cost`

Тип `float` · Запись `set_enter_cost` · Чтение `get_enter_cost` · По умолчанию `0.0`

Когда поиск пути заходит на эту ссылку из навигационной сетки другого региона, значение `enter_cost` добавляется к расстоянию пути для определения кратчайшего пути.

<a id="entry-b034d4d78d1344"></a>

### `navigation_layers`

Тип `int` · Запись `set_navigation_layers` · Чтение `get_navigation_layers` · По умолчанию `1`

Битовое поле, определяющее все навигационные слои, к которым принадлежит ссылка. Эти навигационные слои будут проверены при запросе пути с помощью `NavigationServer2D.map_get_path`.

<a id="entry-7dca5e3ba95c54"></a>

### `start_position`

Тип `Vector2` · Запись `set_start_position` · Чтение `get_start_position` · По умолчанию `Vector2(0, 0)`

Начальная позиция ссылки.
Эта позиция будет искать ближайший полигон в навигационной сетке для присоединения.
Расстояние, на котором будет искать ссылка, контролируется `NavigationServer2D.map_set_link_connection_radius`.

<a id="entry-2a8d3a83c0c6cb"></a>

### `travel_cost`

Тип `float` · Запись `set_travel_cost` · Чтение `get_travel_cost` · По умолчанию `1.0`

При поиске пути по ссылке пройденное расстояние умножается на `travel_cost` для определения кратчайшего пути.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[navigation_link_2d.cpp, строка 160](../source/scene/15fa7b5c33cbaa.html#f7)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[navigation_link_2d.h, строка 71](../source/scene/df5de8702c53d0.html#f0)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5c3dc97bb5673"></a>

### `set_bidirectional(bidirectional: bool) → void`

[navigation_link_2d.cpp, строка 193](../source/scene/15fa7b5c33cbaa.html#f10)

Записывает значение свойства `bidirectional`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d5944209f3f655"></a>

### `is_bidirectional() → bool`

[navigation_link_2d.h, строка 77](../source/scene/df5de8702c53d0.html#f1)

Возвращает значение свойства `bidirectional`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-796d851f76938d"></a>

### `set_navigation_layers(navigation_layers: int) → void`

[navigation_link_2d.cpp, строка 207](../source/scene/15fa7b5c33cbaa.html#f11)

Записывает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc8a7bd0b73049"></a>

### `get_navigation_layers() → int`

[navigation_link_2d.h, строка 80](../source/scene/df5de8702c53d0.html#f2)

Возвращает значение свойства `navigation_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-785099fe93dbda"></a>

### `set_start_position(position: Vector2) → void`

[navigation_link_2d.cpp, строка 239](../source/scene/15fa7b5c33cbaa.html#f14)

Записывает значение свойства `start_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12fd957e5bce2c"></a>

### `get_start_position() → Vector2`

[navigation_link_2d.h, строка 86](../source/scene/df5de8702c53d0.html#f3)

Возвращает значение свойства `start_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ec410d8c692dd"></a>

### `set_end_position(position: Vector2) → void`

[navigation_link_2d.cpp, строка 259](../source/scene/15fa7b5c33cbaa.html#f15)

Записывает значение свойства `end_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-15fa3e7c88eb37"></a>

### `get_end_position() → Vector2`

[navigation_link_2d.h, строка 89](../source/scene/df5de8702c53d0.html#f4)

Возвращает значение свойства `end_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-588d001f402ba6"></a>

### `set_enter_cost(enter_cost: float) → void`

[navigation_link_2d.cpp, строка 311](../source/scene/15fa7b5c33cbaa.html#f20)

Записывает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb6be5ee2cf475"></a>

### `get_enter_cost() → float`

[navigation_link_2d.h, строка 98](../source/scene/df5de8702c53d0.html#f5)

Возвращает значение свойства `enter_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc7f33b3f31c21"></a>

### `set_travel_cost(travel_cost: float) → void`

[navigation_link_2d.cpp, строка 322](../source/scene/15fa7b5c33cbaa.html#f21)

Записывает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c678a77692d9a3"></a>

### `get_travel_cost() → float`

[navigation_link_2d.h, строка 101](../source/scene/df5de8702c53d0.html#f6)

Возвращает значение свойства `travel_cost`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/navigation/navigation_link_2d.cpp](../source/scene/15fa7b5c33cbaa.html)
- [scene/2d/navigation/navigation_link_2d.h](../source/scene/df5de8702c53d0.html)
