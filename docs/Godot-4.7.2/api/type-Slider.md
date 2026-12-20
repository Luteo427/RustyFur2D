# Slider

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Slider.xml)

Абстрактный базовый класс для ползунков.

Абстрактный базовый класс для ползунков, используемых для регулировки значения путем перемещения захвата вдоль горизонтальной или вертикальной оси. Ползунки — это элементы управления на основе [Range](type-Range.md).

core · Создание экземпляра через ClassDB отключено

## Свойства

<a id="entry-76511f7980edcb"></a>

### `editable`

Тип `bool` · Запись `set_editable` · Чтение `is_editable` · По умолчанию `true` · keywords `readonly, disabled, enabled`

Если `true`, с ползунком можно взаимодействовать. Если `false`, значение можно изменить только с помощью кода.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Slider.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-dc38a99697b192"></a>

### `scrollable`

Тип `bool` · Запись `set_scrollable` · Чтение `is_scrollable` · По умолчанию `true`

Если `true`, значение можно изменить с помощью колесика мыши.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · Переопределяет `Range` · По умолчанию `1.0`

Свойство унаследовано от [Range](type-Range.md). Здесь приведено значение для Slider.

Если значение параметра `value` больше `0.0`, оно всегда будет округляться до кратного значения этого свойства, превышающего `min_value`. Например, если `min_value` равно `0.1`, а step равно `0.2`, то значение параметра `value` будет ограничено значениями `0.1`, `0.3`, `0.5` и так далее. Если `rounded` также равно `true`, значение параметра `value` сначала будет округляться до кратного значения этого свойства, а затем до ближайшего целого числа.

<a id="entry-09d0683a352e01"></a>

### `tick_count`

Тип `int` · Запись `set_ticks` · Чтение `get_ticks` · По умолчанию `0`

Количество отметок, отображаемых на ползунке, включая отметки границ. Отметки — это равномерно распределенные маркеры значений.

<a id="entry-7fef01c9cbf611"></a>

### `ticks_on_borders`

Тип `bool` · Запись `set_ticks_on_borders` · Чтение `get_ticks_on_borders` · По умолчанию `false`

Если `true`, ползунок отобразит отметки для минимальных и максимальных значений.

<a id="entry-5f17e33573e1f5"></a>

### `ticks_position`

Тип `int` · Запись `set_ticks_position` · Чтение `get_ticks_position` · Перечисление `Slider.TickPosition` · По умолчанию `0`

Задаёт положение делений. Подробности см. в `TickPosition`.

## Элементы темы

<a id="entry-e6c8c10185a718"></a>

### `center_grabber`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Булева константа. Если `1`, размер текстуры граббера будет проигнорирован, и он будет вписываться в границы ползунка, основываясь только на его центральном положении.

<a id="entry-9e068c2ca7f09f"></a>

### `grabber_offset`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальное или горизонтальное смещение захвата.

<a id="entry-5c2753705ce1b9"></a>

### `tick_offset`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальное или горизонтальное смещение делений. Смещение обратное для верхних или левых делений.

<a id="entry-9d63ba55654f25"></a>

### `grabber`

Категория темы `icon` · Тип `Texture2D`

Текстура для захвата (перетаскиваемого элемента).

<a id="entry-9eed1dc2a58e4f"></a>

### `grabber_disabled`

Категория темы `icon` · Тип `Texture2D`

Текстура для граббера, когда он отключен.

<a id="entry-c598553a211dfd"></a>

### `grabber_highlight`

Категория темы `icon` · Тип `Texture2D`

Текстура для захвата, когда он сфокусирован.

<a id="entry-6e728c0519ad8a"></a>

### `tick`

Категория темы `icon` · Тип `Texture2D`

Текстура для тактов, видимая, когда `Slider.tick_count` больше 0.

<a id="entry-db37654f9432fe"></a>

### `grabber_area`

Категория темы `style` · Тип `StyleBox`

Фон области слева или снизу от граббера.

<a id="entry-d17654538977ec"></a>

### `grabber_area_highlight`

Категория темы `style` · Тип `StyleBox`

Фон области слева или снизу от захвата, который отображается при наведении на него курсора или фокусировке.

<a id="entry-0556934a900ebf"></a>

### `slider`

Категория темы `style` · Тип `StyleBox`

Фон для всего слайдера. Влияет на высоту или ширину `grabber_area`.

## Сигналы

<a id="entry-3ba0766bae4731"></a>

### `drag_ended(value_changed: bool)`

Выдается, когда перестает перетаскиваться граббер. Если `value_changed` равно `true`, `Range.value` отличается от значения, когда перетаскивание было начато.

<a id="entry-5e59fe622c069c"></a>

### `drag_started()`

Выдается, когда начинается перетаскивание захвата. Выдается перед соответствующим сигналом `Range.value_changed`.

## Константы и перечисления

<a id="entry-c7a04cecd12bce"></a>

### `TICK_POSITION_BOTTOM_RIGHT`

Значение `0` · Перечисление `TickPosition`

Размещает галочки внизу [HSlider](type-HSlider.md) или справа от [VSlider](type-VSlider.md).

<a id="entry-6a064679b858ff"></a>

### `TICK_POSITION_TOP_LEFT`

Значение `1` · Перечисление `TickPosition`

Размещает галочки в верхней части [HSlider](type-HSlider.md) или слева от [VSlider](type-VSlider.md).

<a id="entry-a8e8bf1a721dd6"></a>

### `TICK_POSITION_BOTH`

Значение `2` · Перечисление `TickPosition`

Устанавливает галочки по обеим сторонам ползунка.

<a id="entry-25459a79cdad6d"></a>

### `TICK_POSITION_CENTER`

Значение `3` · Перечисление `TickPosition`

Размещает галочки в центре ползунка.

## Дополнительные методы в дампе Windows

<a id="entry-0180e0185d696e"></a>

### `set_ticks(count: int) → void`

[slider.cpp, строка 390](../source/scene/d824a12fe8cb67.html#f6)

Записывает значение свойства `tick_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfe79aaf23e8fc"></a>

### `get_ticks() → int`

[slider.cpp, строка 399](../source/scene/d824a12fe8cb67.html#f7)

Возвращает значение свойства `tick_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b893f6f02b04c8"></a>

### `get_ticks_on_borders() → bool`

[slider.cpp, строка 403](../source/scene/d824a12fe8cb67.html#f8)

Возвращает значение свойства `ticks_on_borders`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a64b213ee8c06a"></a>

### `set_ticks_on_borders(ticks_on_border: bool) → void`

[slider.cpp, строка 411](../source/scene/d824a12fe8cb67.html#f10)

Записывает значение свойства `ticks_on_borders`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5e2b55fe008ba"></a>

### `get_ticks_position() → enum::Slider.TickPosition`

[slider.cpp, строка 407](../source/scene/d824a12fe8cb67.html#f9)

Возвращает значение свойства `ticks_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7feb8e79857b9d"></a>

### `set_ticks_position(ticks_on_border: enum::Slider.TickPosition) → void`

[slider.cpp, строка 420](../source/scene/d824a12fe8cb67.html#f11)

Записывает значение свойства `ticks_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b980d135e84b80"></a>

### `set_editable(editable: bool) → void`

[slider.cpp, строка 429](../source/scene/d824a12fe8cb67.html#f12)

Записывает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70a0e85d728611"></a>

### `is_editable() → bool`

[slider.cpp, строка 439](../source/scene/d824a12fe8cb67.html#f13)

Возвращает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9449b7eef872e8"></a>

### `set_scrollable(scrollable: bool) → void`

[slider.cpp, строка 443](../source/scene/d824a12fe8cb67.html#f14)

Записывает значение свойства `scrollable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2d27b070667ae"></a>

### `is_scrollable() → bool`

[slider.cpp, строка 447](../source/scene/d824a12fe8cb67.html#f15)

Возвращает значение свойства `scrollable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/slider.cpp](../source/scene/d824a12fe8cb67.html)
