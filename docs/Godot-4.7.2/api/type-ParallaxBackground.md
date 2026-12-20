# ParallaxBackground

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CanvasLayer](type-CanvasLayer.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ParallaxBackground.xml)

Узел, используемый для создания параллаксного прокручиваемого фона.

ParallaxBackground использует один или несколько дочерних узлов [ParallaxLayer](type-ParallaxLayer.md) для создания эффекта параллакса. Каждый [ParallaxLayer](type-ParallaxLayer.md) может двигаться с разной скоростью с помощью `ParallaxLayer.motion_offset`. Это создает иллюзию глубины в 2D-игре. Если не используется с [Camera2D](type-Camera2D.md), необходимо вручную рассчитать `scroll_offset`.
**Примечание:** Каждый [ParallaxBackground](type-ParallaxBackground.md) рисуется на одном определенном [Viewport](type-Viewport.md) и не может совместно использоваться несколькими [Viewport](type-Viewport.md), см. `CanvasLayer.custom_viewport`. При использовании нескольких [Viewport](type-Viewport.md), например, в игре с разделенным экраном, необходимо создать отдельный [ParallaxBackground](type-ParallaxBackground.md) для каждого [Viewport](type-Viewport.md), на котором вы хотите его нарисовать.

**deprecated** Вместо этого используйте узел [Parallax2D](type-Parallax2D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-d19e83a10e987b"></a>

### `layer`

Тип `int` · Запись `set_layer` · Чтение `get_layer` · Переопределяет `CanvasLayer` · По умолчанию `-100`

Свойство унаследовано от [CanvasLayer](type-CanvasLayer.md). Здесь приведено значение для ParallaxBackground.

Индекс слоя для порядка отрисовки. Меньшие значения рисуются позади больших значений.
**Примечание:** Если несколько CanvasLayers имеют одинаковый индекс слоя, то дочерние элементы [CanvasItem](type-CanvasItem.md) одного CanvasLayer рисуются позади дочерних элементов [CanvasItem](type-CanvasItem.md) другого CanvasLayer. Какой CanvasLayer рисуется впереди, не определено.
**Примечание:** Индекс слоя должен быть между `RenderingServer.CANVAS_LAYER_MIN` и `RenderingServer.CANVAS_LAYER_MAX` (включительно). Любое другое значение будет переноситься.

<a id="entry-15318e8005c85b"></a>

### `scroll_base_offset`

Тип `Vector2` · Запись `set_scroll_base_offset` · Чтение `get_scroll_base_offset` · По умолчанию `Vector2(0, 0)`

Смещение базовой позиции для всех дочерних элементов [ParallaxLayer](type-ParallaxLayer.md).

<a id="entry-91619a806237e4"></a>

### `scroll_base_scale`

Тип `Vector2` · Запись `set_scroll_base_scale` · Чтение `get_scroll_base_scale` · По умолчанию `Vector2(1, 1)`

Базовый масштаб движения для всех дочерних элементов [ParallaxLayer](type-ParallaxLayer.md).

<a id="entry-d539e79f21dfd3"></a>

### `scroll_ignore_camera_zoom`

Тип `bool` · Запись `set_ignore_camera_zoom` · Чтение `is_ignore_camera_zoom` · По умолчанию `false`

Если `true`, элементы в дочернем элементе [ParallaxLayer](type-ParallaxLayer.md) не подвержены влиянию уровня масштабирования камеры.

<a id="entry-bb7fe98768e4a0"></a>

### `scroll_limit_begin`

Тип `Vector2` · Запись `set_limit_begin` · Чтение `get_limit_begin` · По умолчанию `Vector2(0, 0)`

Верхний левый предел для начала прокрутки. Если камера находится за пределами этого предела, фон перестанет прокручиваться. Для работы должно быть ниже `scroll_limit_end`.

<a id="entry-513eb71a49988f"></a>

### `scroll_limit_end`

Тип `Vector2` · Запись `set_limit_end` · Чтение `get_limit_end` · По умолчанию `Vector2(0, 0)`

Нижний правый предел прокрутки до конца. Если камера находится за пределами этого предела, фон перестанет прокручиваться. Для работы должно быть больше `scroll_limit_begin`.

<a id="entry-bb46ca0b385223"></a>

### `scroll_offset`

Тип `Vector2` · Запись `set_scroll_offset` · Чтение `get_scroll_offset` · По умолчанию `Vector2(0, 0)`

Значение прокрутки ParallaxBackground. Рассчитывается автоматически при использовании [Camera2D](type-Camera2D.md), но может использоваться для ручного управления прокруткой при отсутствии камеры.

## Дополнительные методы в дампе Windows

<a id="entry-8d3da18e158c36"></a>

### `set_scroll_offset(offset: Vector2) → void`

[parallax_background.cpp, строка 64](../source/scene/59f502e2ad913e.html#f4)

Записывает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44e3e4043688ee"></a>

### `get_scroll_offset() → Vector2`

[parallax_background.cpp, строка 113](../source/scene/59f502e2ad913e.html#f6)

Возвращает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0d1cf38d2bd615"></a>

### `set_scroll_base_offset(offset: Vector2) → void`

[parallax_background.cpp, строка 117](../source/scene/59f502e2ad913e.html#f7)

Записывает значение свойства `scroll_base_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9acb9dfe189a4b"></a>

### `get_scroll_base_offset() → Vector2`

[parallax_background.cpp, строка 122](../source/scene/59f502e2ad913e.html#f8)

Возвращает значение свойства `scroll_base_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-829bf1ab10849f"></a>

### `set_scroll_base_scale(scale: Vector2) → void`

[parallax_background.cpp, строка 126](../source/scene/59f502e2ad913e.html#f9)

Записывает значение свойства `scroll_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62d98904572b46"></a>

### `get_scroll_base_scale() → Vector2`

[parallax_background.cpp, строка 131](../source/scene/59f502e2ad913e.html#f10)

Возвращает значение свойства `scroll_base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e77c3fa00b000"></a>

### `set_limit_begin(offset: Vector2) → void`

[parallax_background.cpp, строка 135](../source/scene/59f502e2ad913e.html#f11)

Записывает значение свойства `scroll_limit_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f974ba1927cd4"></a>

### `get_limit_begin() → Vector2`

[parallax_background.cpp, строка 140](../source/scene/59f502e2ad913e.html#f12)

Возвращает значение свойства `scroll_limit_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-03f453b3ef3765"></a>

### `set_limit_end(offset: Vector2) → void`

[parallax_background.cpp, строка 144](../source/scene/59f502e2ad913e.html#f13)

Записывает значение свойства `scroll_limit_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-179a3dd265d8e9"></a>

### `get_limit_end() → Vector2`

[parallax_background.cpp, строка 149](../source/scene/59f502e2ad913e.html#f14)

Возвращает значение свойства `scroll_limit_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75034bbfa8d0f5"></a>

### `set_ignore_camera_zoom(ignore: bool) → void`

[parallax_background.cpp, строка 153](../source/scene/59f502e2ad913e.html#f15)

Записывает значение свойства `scroll_ignore_camera_zoom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-529200d998c428"></a>

### `is_ignore_camera_zoom() → bool`

[parallax_background.cpp, строка 157](../source/scene/59f502e2ad913e.html#f16)

Возвращает значение свойства `scroll_ignore_camera_zoom`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/2d/parallax_background.cpp](../source/scene/59f502e2ad913e.html)
