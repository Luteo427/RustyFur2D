# SplitContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SplitContainer.xml)

Контейнер, в котором элементы управления для дочерних узлов располагаются горизонтально или вертикально, и предусмотрены захваты для регулировки соотношения разделения пространства между ними.

Контейнер, который располагает дочерние элементы управления горизонтально или вертикально и создает между ними захватные элементы. Захватные элементы можно перетаскивать, чтобы изменять соотношение размеров между дочерними элементами управления.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-442bfb95d2caf9"></a>

### `clamp_split_offset(priority_index: int = 0) → void`

[split_container.cpp, строка 1528](../source/scene/f60f0097f992d7.html#f48)

Ограничивает значения `split_offsets`, чтобы гарантировать, что они находятся в допустимых диапазонах и не перекрываются друг с другом. При возникновении перекрытий этот метод отдает приоритет одному смещению разделения (по индексу `priority_index`), ограничивая все перекрывающиеся смещения разделения этим смещением.

<a id="entry-9a0c421f13137b"></a>

### `get_drag_area_control() → Control`

[split_container.h, строка 240](../source/scene/d5189a3be5ac61.html#f0)

Возвращает область перетаскивания [Control](type-Control.md). Например, вы можете переместить предварительно настроенную кнопку в область перетаскивания [Control](type-Control.md), чтобы она перемещалась вместе с разделительной полосой. Попробуйте установить якоря [Button](type-Button.md) на `center` до вызова `reparent()`.


```
$BarnacleButton.reparent($SplitContainer.get_drag_area_control())
```


**Примечание:** Область перетаскивания [Control](type-Control.md) рисуется поверх дочерних элементов [SplitContainer](type-SplitContainer.md), поэтому объекты рисования [CanvasItem](type-CanvasItem.md), вызываемые из [Control](type-Control.md), и дочерние элементы, добавленные в [Control](type-Control.md), также будут отображаться поверх дочерних элементов [SplitContainer](type-SplitContainer.md). Попробуйте установить `Control.mouse_filter` пользовательских дочерних элементов на `Control.MOUSE_FILTER_IGNORE`, чтобы предотвратить блокировку мыши при перетаскивании, если это необходимо.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою.

**deprecated** Вместо этого используйте первый элемент метода `get_drag_area_controls`.

<a id="entry-4bba070f9ce793"></a>

### `get_drag_area_controls() → Control[]`

[split_container.cpp, строка 1677](../source/scene/f60f0097f992d7.html#f67)

Возвращает массив элементов управления [Control](type-Control.md) области перетаскивания. Это интерактивные узлы [Control](type-Control.md) между каждым дочерним элементом. Например, это можно использовать для добавления предварительно настроенной кнопки к элементу управления [Control](type-Control.md) области перетаскивания, чтобы она располагалась рядом с разделительной полосой. Попробуйте установить привязки [Button](type-Button.md) в `center` перед вызовом `Node.reparent`.


```
$BarnacleButton.reparent($SplitContainer.get_drag_area_controls()[0])
```


**Примечание:** Элементы управления [Control](type-Control.md) области перетаскивания отображаются поверх дочерних элементов [SplitContainer](type-SplitContainer.md), поэтому [CanvasItem](type-CanvasItem.md) рисует объекты, вызываемые из области перетаскивания, и дочерние элементы, добавленные к ней, также будут отображаться поверх дочерних элементов [SplitContainer](type-SplitContainer.md). Попробуйте установить для элемента `Control.mouse_filter` пользовательских дочерних элементов значение `Control.MOUSE_FILTER_IGNORE`, чтобы предотвратить блокировку перетаскивания мыши, если это необходимо.
**Предупреждение:** Это необходимые внутренние узлы, их удаление или освобождение может привести к сбою.

## Свойства

<a id="entry-0b0bdd44f111a8"></a>

### `collapsed`

Тип `bool` · Запись `set_collapsed` · Чтение `is_collapsed` · По умолчанию `false`

Если `true`, перетаскиватели будут отключены, а размеры дочерних элементов будут такими, как если бы все `split_offsets` было `0`.

<a id="entry-2a0d1c48a2ef72"></a>

### `drag_area_highlight_in_editor`

Тип `bool` · Запись `set_drag_area_highlight_in_editor` · Чтение `is_drag_area_highlight_in_editor_enabled` · По умолчанию `false`

Выделяет область перетаскивания [Rect2](type-Rect2.md), чтобы вы могли видеть, где она находится во время разработки. Область перетаскивания золотая, если `dragging_enabled` равно `true`, и красная, если `false`.

<a id="entry-eb9be93f642d8e"></a>

### `drag_area_margin_begin`

Тип `int` · Запись `set_drag_area_margin_begin` · Чтение `get_drag_area_margin_begin` · По умолчанию `0`

Уменьшает размер области перетаскивания и разделительной полосы `split_bar_background` в начале контейнера.

<a id="entry-a89d687eb39d9e"></a>

### `drag_area_margin_end`

Тип `int` · Запись `set_drag_area_margin_end` · Чтение `get_drag_area_margin_end` · По умолчанию `0`

Уменьшает размер области перетаскивания и разделительной полосы `split_bar_background` в конце контейнера.

<a id="entry-c3a1b270e10285"></a>

### `drag_area_offset`

Тип `int` · Запись `set_drag_area_offset` · Чтение `get_drag_area_offset` · По умолчанию `0`

Смещает область перетаскивания по оси контейнера, чтобы предотвратить перекрытие области перетаскивания [ScrollBar](type-ScrollBar.md) или другого выбираемого [Control](type-Control.md) дочернего узла.

<a id="entry-9cbef0f604f3f6"></a>

### `drag_nested_intersections`

Тип `bool` · Запись `set_drag_nested_intersections` · Чтение `is_dragging_nested_intersections` · По умолчанию `false`

Добавляет дополнительные перетаскиватели в месте пересечения перетаскивателей двух SplitContainer, позволяя перетаскивать оба одновременно. Для обоих SplitContainer это должно быть установлено в `true`, и один из них должен быть потомком другого. Они также должны быть ортогональны (их `vertical` различны), и потомок должен находиться рядом по крайней мере с одним из перетаскивателей предка (в пределах `minimum_grab_thickness`).

<a id="entry-39853e725f96b8"></a>

### `dragger_visibility`

Тип `int` · Запись `set_dragger_visibility` · Чтение `get_dragger_visibility` · Перечисление `SplitContainer.DraggerVisibility` · По умолчанию `0`

Определяет видимость перетаскивателя. Это свойство не определяет, включено ли перетаскивание или нет. Для этого используйте `dragging_enabled`.

<a id="entry-90cf18592f2635"></a>

### `dragging_enabled`

Тип `bool` · Запись `set_dragging_enabled` · Чтение `is_dragging_enabled` · По умолчанию `true`

Включает или отключает раздельное перетаскивание.

<a id="entry-da7b453b1d4444"></a>

### `split_offset`

Тип `int` · Запись `set_split_offset` · Чтение `get_split_offset` · По умолчанию `0`

Первый элемент `split_offsets`.

**deprecated** Вместо этого используйте `split_offsets`. Первый элемент массива — это смещение разделения между первыми двумя дочерними элементами.

<a id="entry-5a9557a24f0eac"></a>

### `split_offsets`

Тип `PackedInt32Array` · Запись `set_split_offsets` · Чтение `get_split_offsets` · По умолчанию `PackedInt32Array(0)`

Смещение для каждого перетаскиваемого элемента в пикселях. Каждое из них представляет собой смещение разделения между узлами [Control](type-Control.md) до и после перетаскиваемого элемента, при этом `0` — положение по умолчанию. Положение по умолчанию определяется флагами расширения и минимальными размерами узлов [Control](type-Control.md). См. `Control.size_flags_horizontal`, `Control.size_flags_vertical` и `Control.size_flags_stretch_ratio`.
Если ни один из узлов [Control](type-Control.md) до перетаскиваемого элемента не расширен, положение по умолчанию будет в начале [SplitContainer](type-SplitContainer.md). Если ни один из узлов [Control](type-Control.md) после перетаскиваемого элемента не расширен, положение по умолчанию будет в конце [SplitContainer](type-SplitContainer.md). Если перетаскиваемый элемент находится между расширенными узлами [Control](type-Control.md), положение по умолчанию будет посередине, исходя из `Control.size_flags_stretch_ratio` и минимальных размеров.
**Примечание:** Если смещения при разделении приводят к перекрытию узлов [Control](type-Control.md), то при определении позиций приоритет будет иметь первое разделение.

<a id="entry-942e9a12b54d0d"></a>

### `touch_dragger_enabled`

Тип `bool` · Запись `set_touch_dragger_enabled` · Чтение `is_touch_dragger_enabled` · По умолчанию `false`

Если `true`, сенсорный манипулятор перетаскивания будет включен для лучшего использования на экранах меньшего размера. В отличие от стандартного захвата, этот манипулятор перекрывает дочерние элементы [SplitContainer](type-SplitContainer.md) и не влияет на их минимальное разделение. Стандартный захват больше не будет отображаться, если эта опция включена.

<a id="entry-dbeb3198c66da5"></a>

### `vertical`

Тип `bool` · Запись `set_vertical` · Чтение `is_vertical` · По умолчанию `false`

Если `true`, [SplitContainer](type-SplitContainer.md) расположит свои дочерние элементы вертикально, а не горизонтально.
Нельзя изменить при использовании [HSplitContainer](type-HSplitContainer.md) и [VSplitContainer](type-VSplitContainer.md).

## Элементы темы

<a id="entry-67421a79ef3fb3"></a>

### `touch_dragger_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.3)`

Цвет сенсорного перетаскивателя.

<a id="entry-af3dee74781977"></a>

### `touch_dragger_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.6)`

Цвет сенсорного ползунка при наведении курсора.

<a id="entry-ecb071e282c3f2"></a>

### `touch_dragger_pressed_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет сенсорного ползунка при нажатии.

<a id="entry-cee21e6673e828"></a>

### `autohide`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Логическое Bool значение. Если `1` (`true`), элементы захвата будут автоматически скрываться, когда они не находятся под курсором. Если `0` (`false`), элементы захвата всегда видны. `dragger_visibility` должен быть `DRAGGER_VISIBLE`.

<a id="entry-d49277552935a7"></a>

### `minimum_grab_thickness`

Категория темы `constant` · Тип `int` · По умолчанию `6`

Минимальная толщина области, на которую пользователи могут щелкнуть, чтобы захватить разделительную полосу. Это гарантирует, что разделительную полосу можно будет перетаскивать, даже если размер `separation` или `h_grabber` / `v_grabber` слишком мал для удобного выбора.

<a id="entry-5e5e1e44c54883"></a>

### `separation`

Категория темы `constant` · Тип `int` · По умолчанию `12`

Толщина разделительной полосы, то есть расстояние между каждым дочерним элементом контейнера. Это значение переопределяется размером значка захвата, если `dragger_visibility` установлено в `DRAGGER_VISIBLE` или `DRAGGER_HIDDEN`, и `separation` меньше размера значка захвата по той же оси.
**Примечание:** Чтобы получить значения `separation` меньше размера значка захвата, например, `1 px` тонкой линии, установите `h_grabber` или `v_grabber` в новое значение [ImageTexture](type-ImageTexture.md), что фактически устанавливает размер значка захвата равным `0 px`.

<a id="entry-9d63ba55654f25"></a>

### `grabber`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для элементов захвата, отображаемых в разделителях. Он используется только в [HSplitContainer](type-HSplitContainer.md) и [VSplitContainer](type-VSplitContainer.md). Для [SplitContainer](type-SplitContainer.md) см. `h_grabber` и `v_grabber`.

<a id="entry-988299bae78645"></a>

### `h_grabber`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для элементов захвата, отображаемых в разделительных линиях, когда `vertical` имеет значение `false`.

<a id="entry-a983a37675dbfd"></a>

### `h_touch_dragger`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для маркера перетаскивания, когда `touch_dragger_enabled` имеет значение `true`, а `vertical` имеет значение `false`.

<a id="entry-a267e821f540e1"></a>

### `touch_dragger`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для ручки перетаскивания, когда `touch_dragger_enabled` равен `true`. Используется только в [HSplitContainer](type-HSplitContainer.md) и [VSplitContainer](type-VSplitContainer.md). Для [SplitContainer](type-SplitContainer.md) см. `h_touch_dragger` и `v_touch_dragger`.

<a id="entry-fd9530e84ade38"></a>

### `v_grabber`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для элементов захвата, отображаемых в разделительных линиях, когда `vertical` имеет значение `true`.

<a id="entry-721aff25affcce"></a>

### `v_touch_dragger`

Категория темы `icon` · Тип `Texture2D`

Значок, используемый для маркера перетаскивания, когда `touch_dragger_enabled` имеет значение `true` и `vertical` имеет значение `true`.

<a id="entry-caeaffcb6c45c2"></a>

### `split_bar_background`

Категория темы `style` · Тип `StyleBox`

Определяет фон разделенной полосы, если ее толщина больше нуля.

## Сигналы

<a id="entry-a4015a00fda1b9"></a>

### `drag_ended()`

Генерируется, когда пользователь заканчивает перетаскивание.

<a id="entry-5e59fe622c069c"></a>

### `drag_started()`

Генерируется, когда пользователь начинает перетаскивание.

<a id="entry-8f6d71ff48212d"></a>

### `dragged(offset: int)`

Вызывается при перетаскивании любого объекта пользователем.

## Константы и перечисления

<a id="entry-30e74de285fcae"></a>

### `DRAGGER_VISIBLE`

Значение `0` · Перечисление `DraggerVisibility`

Значок раздельного перетаскивателя всегда виден, когда `autohide` равно `false`, в противном случае виден только при наведении курсора на него.
Размер значка захвата определяет минимальное `separation`.
Значок перетаскивателя автоматически скрывается, если длина значка захвата больше, чем разделительная полоса.

<a id="entry-767711c1811b3d"></a>

### `DRAGGER_HIDDEN`

Значение `1` · Перечисление `DraggerVisibility`

Значок раздельного перетаскивателя никогда не отображается независимо от значения `autohide`.
Размер значка перетаскивателя определяет минимальное `separation`.

<a id="entry-7b45a71306b984"></a>

### `DRAGGER_HIDDEN_COLLAPSED`

Значение `2` · Перечисление `DraggerVisibility`

Значок перетаскивателя для разделения не отображается, а полоса разделения свернута до нулевой толщины.

## Дополнительные методы в дампе Windows

<a id="entry-55749e092f480f"></a>

### `set_split_offsets(offsets: PackedInt32Array) → void`

[split_container.cpp, строка 1515](../source/scene/f60f0097f992d7.html#f46)

Записывает значение свойства `split_offsets`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40134009450de2"></a>

### `get_split_offsets() → PackedInt32Array`

[split_container.cpp, строка 1524](../source/scene/f60f0097f992d7.html#f47)

Возвращает значение свойства `split_offsets`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce73f8d8107fa1"></a>

### `set_collapsed(collapsed: bool) → void`

[split_container.cpp, строка 1539](../source/scene/f60f0097f992d7.html#f49)

Записывает значение свойства `collapsed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df2005ecda4ea5"></a>

### `is_collapsed() → bool`

[split_container.cpp, строка 1559](../source/scene/f60f0097f992d7.html#f52)

Возвращает значение свойства `collapsed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8761b8019d87cd"></a>

### `set_dragger_visibility(mode: enum::SplitContainer.DraggerVisibility) → void`

[split_container.cpp, строка 1547](../source/scene/f60f0097f992d7.html#f50)

Записывает значение свойства `dragger_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1dcec92a44e3fa"></a>

### `get_dragger_visibility() → enum::SplitContainer.DraggerVisibility`

[split_container.cpp, строка 1555](../source/scene/f60f0097f992d7.html#f51)

Возвращает значение свойства `dragger_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a45bfe4c886b98"></a>

### `set_vertical(vertical: bool) → void`

[split_container.cpp, строка 1563](../source/scene/f60f0097f992d7.html#f53)

Записывает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07940723d3bb00"></a>

### `is_vertical() → bool`

[split_container.cpp, строка 1577](../source/scene/f60f0097f992d7.html#f54)

Возвращает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7cbb77d701c70b"></a>

### `set_dragging_enabled(dragging_enabled: bool) → void`

[split_container.cpp, строка 1581](../source/scene/f60f0097f992d7.html#f55)

Записывает значение свойства `dragging_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d46d029f92333f"></a>

### `is_dragging_enabled() → bool`

[split_container.cpp, строка 1602](../source/scene/f60f0097f992d7.html#f56)

Возвращает значение свойства `dragging_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e8c7562c5b292"></a>

### `set_drag_area_margin_begin(margin: int) → void`

[split_container.cpp, строка 1630](../source/scene/f60f0097f992d7.html#f59)

Записывает значение свойства `drag_area_margin_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a16344b9e7585e"></a>

### `get_drag_area_margin_begin() → int`

[split_container.cpp, строка 1638](../source/scene/f60f0097f992d7.html#f60)

Возвращает значение свойства `drag_area_margin_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d48baba087fc81"></a>

### `set_drag_area_margin_end(margin: int) → void`

[split_container.cpp, строка 1642](../source/scene/f60f0097f992d7.html#f61)

Записывает значение свойства `drag_area_margin_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53711a1cb979b3"></a>

### `get_drag_area_margin_end() → int`

[split_container.cpp, строка 1650](../source/scene/f60f0097f992d7.html#f62)

Возвращает значение свойства `drag_area_margin_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-591a0f0ecdbc76"></a>

### `set_drag_area_offset(offset: int) → void`

[split_container.cpp, строка 1654](../source/scene/f60f0097f992d7.html#f63)

Записывает значение свойства `drag_area_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f8c51f663abc9c"></a>

### `get_drag_area_offset() → int`

[split_container.cpp, строка 1662](../source/scene/f60f0097f992d7.html#f64)

Возвращает значение свойства `drag_area_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-498c40cd692b45"></a>

### `set_drag_area_highlight_in_editor(drag_area_highlight_in_editor: bool) → void`

Записывает значение свойства `drag_area_highlight_in_editor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f34fc5db4209f9"></a>

### `is_drag_area_highlight_in_editor_enabled() → bool`

Возвращает значение свойства `drag_area_highlight_in_editor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb6e023fa140a1"></a>

### `set_touch_dragger_enabled(enabled: bool) → void`

[split_container.cpp, строка 1686](../source/scene/f60f0097f992d7.html#f68)

Записывает значение свойства `touch_dragger_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c18ee987943144"></a>

### `is_touch_dragger_enabled() → bool`

[split_container.cpp, строка 1696](../source/scene/f60f0097f992d7.html#f69)

Возвращает значение свойства `touch_dragger_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ad8696ae2f35a"></a>

### `set_drag_nested_intersections(enabled: bool) → void`

[split_container.cpp, строка 1710](../source/scene/f60f0097f992d7.html#f71)

Записывает значение свойства `drag_nested_intersections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c03876056c7382"></a>

### `is_dragging_nested_intersections() → bool`

[split_container.cpp, строка 1726](../source/scene/f60f0097f992d7.html#f72)

Возвращает значение свойства `drag_nested_intersections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bb89f7ebe0ed"></a>

### `set_split_offset(offset: int) → void`

[split_container.cpp, строка 1500](../source/scene/f60f0097f992d7.html#f44)

Записывает значение свойства `split_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d0556bac0d26e1"></a>

### `get_split_offset() → int`

[split_container.cpp, строка 1510](../source/scene/f60f0097f992d7.html#f45)

Возвращает значение свойства `split_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/split_container.compat.inc](../source/scene/b78bbe16472ae6.html)
- [scene/gui/split_container.cpp](../source/scene/f60f0097f992d7.html)
- [scene/gui/split_container.h](../source/scene/d5189a3be5ac61.html)
