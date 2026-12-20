# RootMotionView

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RootMotionView.xml)

Помощник, доступный только редактору, для настройки корневого движения в [AnimationMixer](type-AnimationMixer.md).

*Root motion* относится к технике анимации, в которой скелет сетки используется для придания импульса персонажу. При работе с 3D-анимацией популярная техника заключается в том, что аниматоры используют кость корневого скелета для придания движения остальной части скелета. Это позволяет анимировать персонажей таким образом, чтобы шаги фактически соответствовали полу под ними. Это также позволяет точно взаимодействовать с объектами во время кинематографии. См. также [AnimationMixer](type-AnimationMixer.md).
**Примечание:** [RootMotionView](type-RootMotionView.md) виден только в редакторе. Он будет автоматически скрыт в запущенном проекте.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using AnimationTree - Root motion](../manual/tutorials/animation/animation_tree.html#root-motion)

## Свойства

<a id="entry-5626616548e6db"></a>

### `animation_path`

Тип `NodePath` · Запись `set_animation_path` · Чтение `get_animation_path` · По умолчанию `NodePath("")`

Путь к узлу [AnimationMixer](type-AnimationMixer.md), который будет использоваться в качестве основы для корневого движения.

<a id="entry-612749fadbd38d"></a>

### `cell_size`

Тип `float` · Запись `set_cell_size` · Чтение `get_cell_size` · По умолчанию `1.0`

Размер ячейки сетки в трехмерных единицах.

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(0.5, 0.5, 1, 1)` · keywords `colour`

Цвет сетки.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `10.0`

Радиус сетки в 3D-единицах. Непрозрачность сетки будет постепенно уменьшаться по мере увеличения расстояния от начала координат, пока не будет достигнут этот `radius`.

<a id="entry-c9b27a3099e3a7"></a>

### `zero_y`

Тип `bool` · Запись `set_zero_y` · Чтение `get_zero_y` · По умолчанию `true`

Если `true`, то все точки сетки будут иметь одну и ту же координату Y (*local* Y = 0). Если `false`, то исходная координата Y точек сохраняется.

## Дополнительные методы в дампе Windows

<a id="entry-4aba51fe4ce075"></a>

### `set_animation_path(path: NodePath) → void`

Записывает значение свойства `animation_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c29f09f1d117f4"></a>

### `get_animation_path() → NodePath`

Возвращает значение свойства `animation_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[root_motion_view.cpp, строка 49](../source/scene/cf29e5d684239a.html#f2)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[root_motion_view.cpp, строка 54](../source/scene/cf29e5d684239a.html#f3)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23c5e9a8d976fc"></a>

### `set_cell_size(size: float) → void`

[root_motion_view.cpp, строка 58](../source/scene/cf29e5d684239a.html#f4)

Записывает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-296ac5ca418e87"></a>

### `get_cell_size() → float`

[root_motion_view.cpp, строка 63](../source/scene/cf29e5d684239a.html#f5)

Возвращает значение свойства `cell_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a8a209b37d500d"></a>

### `set_radius(size: float) → void`

[root_motion_view.cpp, строка 67](../source/scene/cf29e5d684239a.html#f6)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[root_motion_view.cpp, строка 72](../source/scene/cf29e5d684239a.html#f7)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d3cd096fef5898"></a>

### `set_zero_y(enable: bool) → void`

[root_motion_view.cpp, строка 76](../source/scene/cf29e5d684239a.html#f8)

Записывает значение свойства `zero_y`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34b7b450718ea9"></a>

### `get_zero_y() → bool`

[root_motion_view.cpp, строка 80](../source/scene/cf29e5d684239a.html#f9)

Возвращает значение свойства `zero_y`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/root_motion_view.cpp](../source/scene/cf29e5d684239a.html)
