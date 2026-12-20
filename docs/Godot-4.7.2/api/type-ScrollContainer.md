# ScrollContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScrollContainer.xml)

Контейнер, используемый для предоставления полос прокрутки дочернему элементу управления при необходимости.

Контейнер, используемый для предоставления дочернему элементу управления полос прокрутки при необходимости. Полосы прокрутки будут автоматически отрисованы справа (для вертикали) или снизу (для горизонтали) и позволят перетаскивать видимый элемент управления (и его дочерние элементы) в пределах ScrollContainer. Полосы прокрутки также автоматически изменят размер захвата на основе `Control.custom_minimum_size` элемента управления относительно ScrollContainer.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-2cc84da3397bc2"></a>

### `ensure_control_visible(control: Control) → void`

[scroll_container.cpp, строка 365](../source/scene/95f68df05abf0d.html#f11)

Гарантирует, что заданный `control` виден (должен быть прямым или косвенным дочерним элементом ScrollContainer). Используется `follow_focus`.
**Примечание:** Это не будет работать на узле, который был только что добавлен в том же кадре. Если вы хотите прокрутить до недавно добавленного дочернего элемента, вы должны дождаться следующего кадра, используя `SceneTree.process_frame`:


```
add_child(child_node)
await get_tree().process_frame
ensure_control_visible(child_node)
```

<a id="entry-154551cb23ce76"></a>

### `get_h_scroll_bar() → HScrollBar`

[scroll_container.cpp, строка 858](../source/scene/95f68df05abf0d.html#f46)

Возвращает горизонтальную полосу прокрутки [HScrollBar](type-HScrollBar.md) этого [ScrollContainer](type-ScrollContainer.md).
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите отключить или скрыть полосу прокрутки, вы можете использовать `horizontal_scroll_mode`.

<a id="entry-3cd28db7e84358"></a>

### `get_v_scroll_bar() → VScrollBar`

[scroll_container.cpp, строка 862](../source/scene/95f68df05abf0d.html#f47)

Возвращает вертикальную полосу прокрутки [VScrollBar](type-VScrollBar.md) этого [ScrollContainer](type-ScrollContainer.md).
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите отключить или скрыть полосу прокрутки, вы можете использовать `vertical_scroll_mode`.

## Свойства

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для ScrollContainer.

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-39c7c944a3215d"></a>

### `draw_focus_border`

Тип `bool` · Запись `set_draw_focus_border` · Чтение `get_draw_focus_border` · По умолчанию `false`

Если `true`, `focus` отрисовывается, когда ScrollContainer или один из его дочерних узлов находится в фокусе.

<a id="entry-01fc887e8e2c19"></a>

### `follow_focus`

Тип `bool` · Запись `set_follow_focus` · Чтение `is_following_focus` · По умолчанию `false`

Если `true`, ScrollContainer автоматически прокрутит до сфокусированных дочерних элементов (включая косвенные дочерние элементы), чтобы убедиться, что они полностью видны.

<a id="entry-8ea8e761ea596e"></a>

### `horizontal_scroll_mode`

Тип `int` · Запись `set_horizontal_scroll_mode` · Чтение `get_horizontal_scroll_mode` · Перечисление `ScrollContainer.ScrollMode` · По умолчанию `1`

Управляет возможностью использования горизонтальной полосы прокрутки и тем, когда она должна быть видна.

<a id="entry-56038049ac7c13"></a>

### `propagate_maximum_size`

Тип `bool` · Запись `set_propagate_maximum_size` · Чтение `is_propagating_maximum_size` · Переопределяет `Control` · По умолчанию `false`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для ScrollContainer.

Если `true`, дочерние элементы этого элемента управления будут использовать значение, возвращаемое `get_combined_maximum_size`, в своих собственных расчетах размера.

<a id="entry-1aaef7a9f7b5b3"></a>

### `scroll_deadzone`

Тип `int` · Запись `set_deadzone` · Чтение `get_deadzone` · По умолчанию `0`

Мертвая зона для сенсорной прокрутки. Меньшая мертвая зона делает прокрутку более чувствительной.

<a id="entry-f50518b763d33f"></a>

### `scroll_hint_mode`

Тип `int` · Запись `set_scroll_hint_mode` · Чтение `get_scroll_hint_mode` · Перечисление `ScrollContainer.ScrollHintMode` · По умолчанию `0`

Будут отображаться подсказки о прокрутке (индикаторы, показывающие, что контент все еще можно прокручивать в определенном направлении).
**Примечание:** Подсказки не будут отображаться, если контент можно прокручивать как вертикально, так и горизонтально.

<a id="entry-2179c9565efa81"></a>

### `scroll_horizontal`

Тип `int` · Запись `set_h_scroll` · Чтение `get_h_scroll` · По умолчанию `0`

Текущее значение горизонтальной прокрутки.
**Примечание:** Если вы устанавливаете это значение в функции `Node._ready` или более ранней, его необходимо обернуть в `Object.set_deferred`, поскольку `Range.max_value` полосы прокрутки еще не инициализирован.


```
func _ready():
	set_deferred("scroll_horizontal", 600)
```

<a id="entry-853571721c3ed9"></a>

### `scroll_horizontal_by_default`

Тип `bool` · Запись `set_scroll_horizontal_by_default` · Чтение `is_scroll_horizontal_by_default` · По умолчанию `false`

Если `true`, колесо мыши прокручивает вид по горизонтали, а удержание `Shift` прокручивает по вертикали.
Если `false` (по умолчанию), колесо мыши прокручивает вид по вертикали, а удержание `Shift` прокручивает по горизонтали.

<a id="entry-95f1e4b9d24505"></a>

### `scroll_horizontal_custom_step`

Тип `float` · Запись `set_horizontal_custom_step` · Чтение `get_horizontal_custom_step` · По умолчанию `-1.0`

Переопределяет `ScrollBar.custom_step`, используемый при нажатии кнопок горизонтального увеличения и уменьшения внутренней полосы прокрутки или при использовании клавиш со стрелками, когда [ScrollBar](type-ScrollBar.md) находится в фокусе.

<a id="entry-f0c1e4461ed361"></a>

### `scroll_vertical`

Тип `int` · Запись `set_v_scroll` · Чтение `get_v_scroll` · По умолчанию `0`

Текущее значение вертикальной прокрутки.
**Примечание:** Раннюю установку необходимо отложить, как и в `scroll_horizontal`.


```
func _ready():
	set_deferred("scroll_vertical", 600)
```

<a id="entry-b0ae9452b86f1b"></a>

### `scroll_vertical_custom_step`

Тип `float` · Запись `set_vertical_custom_step` · Чтение `get_vertical_custom_step` · По умолчанию `-1.0`

Переопределяет `ScrollBar.custom_step`, используемый при нажатии кнопок вертикального увеличения и уменьшения внутренней полосы прокрутки или при использовании клавиш со стрелками, когда [ScrollBar](type-ScrollBar.md) находится в фокусе.

<a id="entry-92de7a8b5adf8f"></a>

### `tile_scroll_hint`

Тип `bool` · Запись `set_tile_scroll_hint` · Чтение `is_scroll_hint_tiled` · По умолчанию `false`

Если `true`, текстура подсказки прокрутки будет мозаичной, а не растянутой. См. `scroll_hint_mode`.

<a id="entry-bc9c93fe39966f"></a>

### `vertical_scroll_mode`

Тип `int` · Запись `set_vertical_scroll_mode` · Чтение `get_vertical_scroll_mode` · Перечисление `ScrollContainer.ScrollMode` · По умолчанию `1`

Управляет возможностью использования вертикальной полосы прокрутки и тем, когда она должна быть видна.

## Элементы темы

<a id="entry-6eba1a165d10c9"></a>

### `scroll_hint_horizontal_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) используется для модуляции текстуры `scroll_hint_horizontal`.

<a id="entry-efb2c3cdd49766"></a>

### `scroll_hint_vertical_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) используется для модуляции текстуры `scroll_hint_vertical`.

<a id="entry-d6226e753b11f9"></a>

### `scrollbar_h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Расстояние между вертикальной полосой прокрутки ScrollContainer и его содержимым, в пикселях. Если минимальный размер содержимого превышает размер ScrollContainer, расстояние не добавляется.

<a id="entry-09d90bb63bba2e"></a>

### `scrollbar_v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Расстояние между горизонтальной полосой прокрутки ScrollContainer и его содержимым, в пикселях. Если минимальный размер содержимого превышает размер ScrollContainer, расстояние не добавляется.

<a id="entry-cd99c084345e06"></a>

### `scroll_hint_horizontal`

Категория темы `icon` · Тип `Texture2D`

Индикатор, который будет отображаться, когда контент еще можно прокручивать по горизонтали. См. `scroll_hint_mode`.

<a id="entry-73f1d6c0833630"></a>

### `scroll_hint_vertical`

Категория темы `icon` · Тип `Texture2D`

Индикатор, который будет отображаться, когда контент еще можно прокручивать вертикально. См. `scroll_hint_mode`.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Граница фокуса [StyleBox](type-StyleBox.md) [ScrollContainer](type-ScrollContainer.md). Используется только если `draw_focus_border` равен `true`.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Фон [StyleBox](type-StyleBox.md) [ScrollContainer](type-ScrollContainer.md).

## Сигналы

<a id="entry-7d4074aa61e011"></a>

### `scroll_ended()`

Выдается, когда прокрутка останавливается при перетаскивании прокручиваемой области *событием касания*. Этот сигнал *не* выдается при прокрутке путем перетаскивания полосы прокрутки, прокрутки колесиком мыши или прокрутки с помощью событий клавиатуры/геймпада.
**Примечание:** Этот сигнал выдается только на Android или iOS, или на настольных/веб-платформах, когда включен `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.

<a id="entry-c5ba5190ee9344"></a>

### `scroll_started()`

Выдается при начале прокрутки при перетаскивании прокручиваемой области с *событием касания*. Этот сигнал *не* выдается при прокрутке путем перетаскивания полосы прокрутки, прокрутки колесиком мыши или прокрутки с помощью событий клавиатуры/геймпада.
**Примечание:** Этот сигнал выдается только на Android или iOS, или на настольных/веб-платформах, когда включен `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.

## Константы и перечисления

<a id="entry-4ef0b4dda29610"></a>

### `SCROLL_MODE_DISABLED`

Значение `0` · Перечисление `ScrollMode`

Прокрутка отключена, полоса прокрутки будет невидима.

<a id="entry-3cc94c4af48868"></a>

### `SCROLL_MODE_AUTO`

Значение `1` · Перечисление `ScrollMode`

Прокрутка включена, полоса прокрутки будет видна только при необходимости, т. е. если содержимое контейнера больше самого контейнера.

<a id="entry-c836cf3f78ed68"></a>

### `SCROLL_MODE_SHOW_ALWAYS`

Значение `2` · Перечисление `ScrollMode`

Прокрутка включена, полоса прокрутки всегда будет видна.

<a id="entry-ffeeb005e8e3de"></a>

### `SCROLL_MODE_SHOW_NEVER`

Значение `3` · Перечисление `ScrollMode`

Прокрутка включена, полоса прокрутки будет скрыта.

<a id="entry-9bde41eb7ed46f"></a>

### `SCROLL_MODE_RESERVE`

Значение `4` · Перечисление `ScrollMode`

Объединяет `SCROLL_MODE_AUTO` и `SCROLL_MODE_SHOW_ALWAYS`. Полоса прокрутки видна только при необходимости, но размер контента регулируется так, как если бы он был виден всегда. Это полезно для обеспечения того, чтобы размер контента оставался неизменным независимо от того, видна ли полоса прокрутки.

<a id="entry-c61d530f1a4066"></a>

### `SCROLL_MODE_MAXIMIZE_FIRST`

Значение `5` · Перечисление `ScrollMode`

Ведёт себя как `SCROLL_MODE_AUTO`, но заставляет [ScrollContainer](type-ScrollContainer.md) сообщать минимальный размер на основе его содержимого (ограниченный `Control.custom_maximum_size`, если он установлен на соответствующей оси). Это позволяет ему сначала увеличиваться и начинать прокрутку только после того, как он будет ограничен.

<a id="entry-8e5971431bbb4a"></a>

### `SCROLL_HINT_MODE_DISABLED`

Значение `0` · Перечисление `ScrollHintMode`

Подсказки при прокрутке никогда не будут отображаться.

<a id="entry-74801b01b0c566"></a>

### `SCROLL_HINT_MODE_ALL`

Значение `1` · Перечисление `ScrollHintMode`

Подсказки при прокрутке будут отображаться вверху и внизу (при вертикальной прокрутке) или слева и справа (при горизонтальной прокрутке).

<a id="entry-3416e9b66b1d08"></a>

### `SCROLL_HINT_MODE_TOP_AND_LEFT`

Значение `2` · Перечисление `ScrollHintMode`

Подсказки при прокрутке будут отображаться вверху (если прокрутка вертикальная) или слева (если прокрутка горизонтальная).

<a id="entry-47e7f2ad519619"></a>

### `SCROLL_HINT_MODE_BOTTOM_AND_RIGHT`

Значение `3` · Перечисление `ScrollHintMode`

Подсказки при прокрутке будут отображаться внизу (если горизонтальная прокрутка) или справа (если горизонтальная прокрутка).

## Дополнительные методы в дампе Windows

<a id="entry-d25f13d5c81128"></a>

### `set_h_scroll(value: int) → void`

[scroll_container.cpp, строка 719](../source/scene/95f68df05abf0d.html#f22)

Записывает значение свойства `scroll_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2cefcdddbd0697"></a>

### `get_h_scroll() → int`

[scroll_container.cpp, строка 724](../source/scene/95f68df05abf0d.html#f23)

Возвращает значение свойства `scroll_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8edc56fd41b2f"></a>

### `set_v_scroll(value: int) → void`

[scroll_container.cpp, строка 728](../source/scene/95f68df05abf0d.html#f24)

Записывает значение свойства `scroll_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a009dff3df549f"></a>

### `get_v_scroll() → int`

[scroll_container.cpp, строка 733](../source/scene/95f68df05abf0d.html#f25)

Возвращает значение свойства `scroll_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c8a5df54f9b2a"></a>

### `set_horizontal_custom_step(value: float) → void`

[scroll_container.cpp, строка 737](../source/scene/95f68df05abf0d.html#f26)

Записывает значение свойства `scroll_horizontal_custom_step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c99c71435b3534"></a>

### `get_horizontal_custom_step() → float`

[scroll_container.cpp, строка 741](../source/scene/95f68df05abf0d.html#f27)

Возвращает значение свойства `scroll_horizontal_custom_step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-47ef662196a25b"></a>

### `set_vertical_custom_step(value: float) → void`

[scroll_container.cpp, строка 745](../source/scene/95f68df05abf0d.html#f28)

Записывает значение свойства `scroll_vertical_custom_step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2a234ceeee356"></a>

### `get_vertical_custom_step() → float`

[scroll_container.cpp, строка 749](../source/scene/95f68df05abf0d.html#f29)

Возвращает значение свойства `scroll_vertical_custom_step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-07a30d2a3df403"></a>

### `set_horizontal_scroll_mode(enable: enum::ScrollContainer.ScrollMode) → void`

[scroll_container.cpp, строка 753](../source/scene/95f68df05abf0d.html#f30)

Записывает значение свойства `horizontal_scroll_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7074992072a65"></a>

### `get_horizontal_scroll_mode() → enum::ScrollContainer.ScrollMode`

[scroll_container.cpp, строка 763](../source/scene/95f68df05abf0d.html#f31)

Возвращает значение свойства `horizontal_scroll_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-978c614eac9699"></a>

### `set_vertical_scroll_mode(enable: enum::ScrollContainer.ScrollMode) → void`

[scroll_container.cpp, строка 767](../source/scene/95f68df05abf0d.html#f32)

Записывает значение свойства `vertical_scroll_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe4902286b09fe"></a>

### `get_vertical_scroll_mode() → enum::ScrollContainer.ScrollMode`

[scroll_container.cpp, строка 777](../source/scene/95f68df05abf0d.html#f33)

Возвращает значение свойства `vertical_scroll_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18202c48a3290c"></a>

### `set_scroll_horizontal_by_default(enable: bool) → void`

[scroll_container.cpp, строка 781](../source/scene/95f68df05abf0d.html#f34)

Записывает значение свойства `scroll_horizontal_by_default`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c7f35985ccaeb7"></a>

### `is_scroll_horizontal_by_default() → bool`

[scroll_container.cpp, строка 785](../source/scene/95f68df05abf0d.html#f35)

Возвращает значение свойства `scroll_horizontal_by_default`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bdd16b163c9bd5"></a>

### `set_deadzone(deadzone: int) → void`

[scroll_container.cpp, строка 793](../source/scene/95f68df05abf0d.html#f37)

Записывает значение свойства `scroll_deadzone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13df7df12ca7db"></a>

### `get_deadzone() → int`

[scroll_container.cpp, строка 789](../source/scene/95f68df05abf0d.html#f36)

Возвращает значение свойства `scroll_deadzone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-edf47ddec86115"></a>

### `set_scroll_hint_mode(scroll_hint_mode: enum::ScrollContainer.ScrollHintMode) → void`

[scroll_container.cpp, строка 797](../source/scene/95f68df05abf0d.html#f38)

Записывает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d69484d762954c"></a>

### `get_scroll_hint_mode() → enum::ScrollContainer.ScrollHintMode`

[scroll_container.cpp, строка 806](../source/scene/95f68df05abf0d.html#f39)

Возвращает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53ee260daca8ac"></a>

### `set_tile_scroll_hint(tile_scroll_hint: bool) → void`

[scroll_container.cpp, строка 810](../source/scene/95f68df05abf0d.html#f40)

Записывает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-50269f3ac9e3b2"></a>

### `is_scroll_hint_tiled() → bool`

[scroll_container.cpp, строка 821](../source/scene/95f68df05abf0d.html#f41)

Возвращает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5df44e3696137f"></a>

### `set_follow_focus(enabled: bool) → void`

[scroll_container.cpp, строка 829](../source/scene/95f68df05abf0d.html#f43)

Записывает значение свойства `follow_focus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f7dcfedb007c7"></a>

### `is_following_focus() → bool`

[scroll_container.cpp, строка 825](../source/scene/95f68df05abf0d.html#f42)

Возвращает значение свойства `follow_focus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0dbc37c3109873"></a>

### `set_draw_focus_border(draw: bool) → void`

[scroll_container.cpp, строка 954](../source/scene/95f68df05abf0d.html#f49)

Записывает значение свойства `draw_focus_border`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d7b355cab7af8"></a>

### `get_draw_focus_border() → bool`

[scroll_container.cpp, строка 964](../source/scene/95f68df05abf0d.html#f50)

Возвращает значение свойства `draw_focus_border`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/gui/scroll_container.cpp](../source/scene/95f68df05abf0d.html)
