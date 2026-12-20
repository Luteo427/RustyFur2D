# CanvasLayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasLayer.xml)

Узел, используемый для независимой визуализации объектов в 2D-сцене.

Узлы, производные от [CanvasItem](type-CanvasItem.md), которые являются прямыми или косвенными потомками [CanvasLayer](type-CanvasLayer.md), будут отрисованы в этом слое. Слой — это числовой индекс, который определяет порядок отрисовки. 2D-сцена по умолчанию визуализируется с индексом `0`, поэтому [CanvasLayer](type-CanvasLayer.md) с индексом `-1` будет отрисован ниже, а [CanvasLayer](type-CanvasLayer.md) с индексом `1` будет отрисован выше. Этот порядок будет сохраняться независимо от `CanvasItem.z_index` узлов в каждом слое.
[CanvasLayer](type-CanvasLayer.md) могут быть скрыты, и они также могут опционально следовать за областью просмотра. Это делает их полезными для HUD, таких как наложения полос здоровья (на слоях `1` и выше) или фонов (на слоях `-1` и ниже).
**Примечание:** Встроенные [Window](type-Window.md) размещаются на слое `1024`. [CanvasItem](type-CanvasItem.md) на слоях `1025` и выше отображаются поверх встроенных окон.
**Примечание:** Каждый [CanvasLayer](type-CanvasLayer.md) рисуется на одном определенном [Viewport](type-Viewport.md) и не может совместно использоваться несколькими [Viewport](type-Viewport.md), см. `custom_viewport`. При использовании нескольких [Viewport](type-Viewport.md), например, в игре с разделенным экраном, вам необходимо создать отдельный [CanvasLayer](type-CanvasLayer.md) для каждого [Viewport](type-Viewport.md), на котором вы хотите его нарисовать.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Viewport and canvas transforms](../manual/tutorials/2d/2d_transforms.html)
- [Canvas layers](../manual/tutorials/2d/canvas_layers.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-768dfbb71e1da3"></a>

### `get_canvas() → RID`

[canvas_layer.cpp, строка 272](../source/scene/9c5a517f19fb66.html#f25)

Модификаторы `const`

Возвращает RID холста, используемого этим слоем.

<a id="entry-d0d454ab8f3a93"></a>

### `get_final_transform() → Transform2D`

[canvas_layer.cpp, строка 94](../source/scene/9c5a517f19fb66.html#f8)

Модификаторы `const`

Возвращает преобразование из системы координат [CanvasLayer](type-CanvasLayer.md)-ов в систему координат [Viewport](type-Viewport.md)-ов.

<a id="entry-89f45edb10a555"></a>

### `hide() → void`

[canvas_layer.cpp, строка 74](../source/scene/9c5a517f19fb66.html#f4)

Скрывает любой [CanvasItem](type-CanvasItem.md) под этим [CanvasLayer](type-CanvasLayer.md). Это эквивалентно установке `visible` на `false`.

<a id="entry-b037425d4b3781"></a>

### `show() → void`

[canvas_layer.cpp, строка 70](../source/scene/9c5a517f19fb66.html#f3)

Показывает любой [CanvasItem](type-CanvasItem.md) под этим [CanvasLayer](type-CanvasLayer.md). Это эквивалентно установке `visible` на `true`.

## Свойства

<a id="entry-d27e7d3530232d"></a>

### `custom_viewport`

Тип `Node` · Запись `set_custom_viewport` · Чтение `get_custom_viewport`

Пользовательский узел [Viewport](type-Viewport.md), назначенный [CanvasLayer](type-CanvasLayer.md). Если `null`, вместо этого используется viewport по умолчанию.

<a id="entry-82ef62116cec7a"></a>

### `follow_viewport_enabled`

Тип `bool` · Запись `set_follow_viewport` · Чтение `is_following_viewport` · По умолчанию `false`

Если включено, [CanvasLayer](type-CanvasLayer.md) сохраняет свое положение в мировом пространстве. Если отключено, [CanvasLayer](type-CanvasLayer.md) остается в фиксированном положении на экране.
Вместе с `follow_viewport_scale` это можно использовать для псевдо-3D-эффекта.

<a id="entry-7816c30892252a"></a>

### `follow_viewport_scale`

Тип `float` · Запись `set_follow_viewport_scale` · Чтение `get_follow_viewport_scale` · По умолчанию `1.0`

Масштабирует слой при использовании `follow_viewport_enabled`. Слои, перемещающиеся на передний план, должны иметь увеличивающиеся масштабы, а слои, перемещающиеся на задний план, должны иметь уменьшающиеся масштабы.

<a id="entry-d19e83a10e987b"></a>

### `layer`

Тип `int` · Запись `set_layer` · Чтение `get_layer` · По умолчанию `1`

Индекс слоя для порядка отрисовки. Меньшие значения рисуются позади больших значений.
**Примечание:** Если несколько CanvasLayers имеют одинаковый индекс слоя, то дочерние элементы [CanvasItem](type-CanvasItem.md) одного CanvasLayer рисуются позади дочерних элементов [CanvasItem](type-CanvasItem.md) другого CanvasLayer. Какой CanvasLayer рисуется впереди, не определено.
**Примечание:** Индекс слоя должен быть между `RenderingServer.CANVAS_LAYER_MIN` и `RenderingServer.CANVAS_LAYER_MAX` (включительно). Любое другое значение будет переноситься.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение базы слоя.

<a id="entry-60156d91126a74"></a>

### `rotation`

Тип `float` · Запись `set_rotation` · Чтение `get_rotation` · По умолчанию `0.0`

Вращение слоя в радианах.

<a id="entry-7d84d7ce9fb83a"></a>

### `scale`

Тип `Vector2` · Запись `set_scale` · Чтение `get_scale` · По умолчанию `Vector2(1, 1)`

Масштаб слоя.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform2D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform2D(1, 0, 0, 1, 0, 0)`

Трансформация слоя.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · По умолчанию `true`

Если `false`, любой [CanvasItem](type-CanvasItem.md) под этим [CanvasLayer](type-CanvasLayer.md) будет скрыт.
В отличие от `CanvasItem.visible`, видимость [CanvasLayer](type-CanvasLayer.md) не распространяется на нижележащие слои.

## Сигналы

<a id="entry-f87590c59f05de"></a>

### `visibility_changed()`

Выдается при изменении видимости слоя. См. `visible`.

## Дополнительные методы в дампе Windows

<a id="entry-e49751999fcea8"></a>

### `set_layer(layer: int) → void`

[canvas_layer.cpp, строка 40](../source/scene/9c5a517f19fb66.html#f0)

Записывает значение свойства `layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b749c3dc4bad5"></a>

### `get_layer() → int`

[canvas_layer.cpp, строка 48](../source/scene/9c5a517f19fb66.html#f1)

Возвращает значение свойства `layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[canvas_layer.cpp, строка 52](../source/scene/9c5a517f19fb66.html#f2)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[canvas_layer.cpp, строка 78](../source/scene/9c5a517f19fb66.html#f5)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e0dc5b66f7a33"></a>

### `set_transform(transform: Transform2D) → void`

[canvas_layer.cpp, строка 82](../source/scene/9c5a517f19fb66.html#f6)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1b2dd2bc00641"></a>

### `get_transform() → Transform2D`

[canvas_layer.cpp, строка 90](../source/scene/9c5a517f19fb66.html#f7)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[canvas_layer.cpp, строка 121](../source/scene/9c5a517f19fb66.html#f11)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[canvas_layer.cpp, строка 130](../source/scene/9c5a517f19fb66.html#f12)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecfc9913521f7f"></a>

### `set_rotation(radians: float) → void`

[canvas_layer.cpp, строка 138](../source/scene/9c5a517f19fb66.html#f13)

Записывает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c3258c766a7352"></a>

### `get_rotation() → float`

[canvas_layer.cpp, строка 147](../source/scene/9c5a517f19fb66.html#f14)

Возвращает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1ec71d75ee6449"></a>

### `set_scale(scale: Vector2) → void`

[canvas_layer.cpp, строка 155](../source/scene/9c5a517f19fb66.html#f15)

Записывает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9bbbf68155d2e"></a>

### `get_scale() → Vector2`

[canvas_layer.cpp, строка 164](../source/scene/9c5a517f19fb66.html#f16)

Возвращает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-240220c3e63ea9"></a>

### `set_follow_viewport(enable: bool) → void`

[canvas_layer.cpp, строка 276](../source/scene/9c5a517f19fb66.html#f26)

Записывает значение свойства `follow_viewport_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2bba2bb6ce0877"></a>

### `is_following_viewport() → bool`

[canvas_layer.cpp, строка 285](../source/scene/9c5a517f19fb66.html#f27)

Возвращает значение свойства `follow_viewport_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ba57798bbdf659"></a>

### `set_follow_viewport_scale(scale: float) → void`

[canvas_layer.cpp, строка 289](../source/scene/9c5a517f19fb66.html#f28)

Записывает значение свойства `follow_viewport_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b988755b04f2b5"></a>

### `get_follow_viewport_scale() → float`

[canvas_layer.cpp, строка 294](../source/scene/9c5a517f19fb66.html#f29)

Возвращает значение свойства `follow_viewport_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a14c46611d050"></a>

### `set_custom_viewport(viewport: Node) → void`

[canvas_layer.cpp, строка 228](../source/scene/9c5a517f19fb66.html#f21)

Записывает значение свойства `custom_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b8ffeaabd00d4e"></a>

### `get_custom_viewport() → Node`

[canvas_layer.cpp, строка 260](../source/scene/9c5a517f19fb66.html#f22)

Возвращает значение свойства `custom_viewport`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/canvas_layer.cpp](../source/scene/9c5a517f19fb66.html)
