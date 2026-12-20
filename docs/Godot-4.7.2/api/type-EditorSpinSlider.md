# EditorSpinSlider

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorSpinSlider.xml)

Элемент управления редактора Godot для редактирования числовых значений.

Этот узел [Control](type-Control.md) используется в доке Inspector редактора для возможности редактирования числовых значений. Может использоваться с [EditorInspectorPlugin](type-EditorInspectorPlugin.md) для воссоздания того же поведения.
Если значение `Range.step` равно `1`, [EditorSpinSlider](type-EditorSpinSlider.md) будет отображать стрелки вверх/вниз, аналогичные [SpinBox](type-SpinBox.md). Если значение `Range.step` не равно `1`, вместо этого будет отображаться ползунок.

editor · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-041a576406adc3"></a>

### `control_state`

Тип `int` · Запись `set_control_state` · Чтение `get_control_state` · Перечисление `EditorSpinSlider.ControlState` · По умолчанию `0`

Состояние, в котором будет находиться элемент управления, используемый для изменения значения.

<a id="entry-9b7171f333b845"></a>

### `deferred_drag_mode`

Тип `bool` · Запись `set_deferred_drag_mode_enabled` · Чтение `is_deferred_drag_mode_enabled` · По умолчанию `false`

Если `true`, изменение с помощью перетаскивания применяется только в конце ввода (например, когда пользователь отпускает кнопку мыши).

<a id="entry-686f1ad5a0391b"></a>

### `editing_integer`

Тип `bool` · Запись `set_editing_integer` · Чтение `is_editing_integer` · По умолчанию `false`

Если `true`, считается, что [EditorSpinSlider](type-EditorSpinSlider.md) редактирует целочисленное значение. Если `false`, считается, что [EditorSpinSlider](type-EditorSpinSlider.md) редактирует значение с плавающей запятой. Это используется для определения того, следует ли отображать ползунок по умолчанию. Ползунок отображается только для чисел с плавающей запятой; для целых чисел используются стрелки вверх-вниз, аналогичные [SpinBox](type-SpinBox.md), если только `control_state` не установлен в `CONTROL_STATE_PREFER_SLIDER`. Также будет использоваться `EditorSettings.interface/inspector/integer_drag_speed` вместо `EditorSettings.interface/inspector/float_drag_speed`, если ползунок доступен.

<a id="entry-e3cf2743fa2bc3"></a>

### `flat`

Тип `bool` · Запись `set_flat` · Чтение `is_flat` · По умолчанию `false`

Если `true`, ползунок не будет рисовать фон.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для EditorSpinSlider.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-25c9555e39878a"></a>

### `hide_slider`

Тип `bool` · Запись `set_hide_slider` · Чтение `is_hiding_slider` · По умолчанию `false`

Если `true`, ползунок и стрелки вверх/вниз скрыты.

**deprecated** Вместо этого используйте `control_state`.

<a id="entry-c2979f897c67c8"></a>

### `label`

Тип `String` · Запись `set_label` · Чтение `get_label` · По умолчанию `""`

Текст, отображаемый слева от значения.

<a id="entry-53abd37a40af80"></a>

### `read_only`

Тип `bool` · Запись `set_read_only` · Чтение `is_read_only` · По умолчанию `false` · keywords `enabled, disabled, editable`

Если `true`, с ползунком нельзя взаимодействовать.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для EditorSpinSlider.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · Переопределяет `Range` · По умолчанию `1.0`

Свойство унаследовано от [Range](type-Range.md). Здесь приведено значение для EditorSpinSlider.

Если значение параметра `value` больше `0.0`, оно всегда будет округляться до кратного значения этого свойства, превышающего `min_value`. Например, если `min_value` равно `0.1`, а step равно `0.2`, то значение параметра `value` будет ограничено значениями `0.1`, `0.3`, `0.5` и так далее. Если `rounded` также равно `true`, значение параметра `value` сначала будет округляться до кратного значения этого свойства, а затем до ближайшего целого числа.

<a id="entry-9ff76a380368df"></a>

### `suffix`

Тип `String` · Запись `set_suffix` · Чтение `get_suffix` · По умолчанию `""`

Суффикс для отображения после значения (блеклым цветом). Обычно это должно быть слово во множественном числе. Возможно, вам придется использовать сокращение, если суффикс слишком длинный для отображения.

## Элементы темы

<a id="entry-2e869d10fd120a"></a>

### `updown`

Категория темы `icon` · Тип `Texture2D`

Одна текстура, представляющая кнопки «вверх» и «вниз».

<a id="entry-30a41bc15229e3"></a>

### `updown_disabled`

Категория темы `icon` · Тип `Texture2D`

Одна текстура, представляющая кнопки «вверх» и «вниз», когда элемент управления доступен только для чтения или отключен.

## Сигналы

<a id="entry-9d3b351cbb1bc1"></a>

### `grabbed()`

Выдается при захвате спиннера/слайдера.

<a id="entry-399fe6ca1b7617"></a>

### `ungrabbed()`

Выдается, когда спиннер/слайдер отпущен.

<a id="entry-6551dd2f6d7db2"></a>

### `updown_pressed()`

Издается при нажатии кнопки «вверх-вниз».

<a id="entry-6f34baeeaa7baa"></a>

### `value_focus_entered()`

Выдается, когда форма значения получает фокус.

<a id="entry-7341eafd6a3a5e"></a>

### `value_focus_exited()`

Выдается, когда форма значения теряет фокус.

## Константы и перечисления

<a id="entry-dcd7a145e87137"></a>

### `CONTROL_STATE_DEFAULT`

Значение `0` · Перечисление `ControlState`

Тип используемого элемента управления будет зависеть от значения параметра `editing_integer`. Стрелки вверх/вниз, если `true`, ползунок, если `false`.

<a id="entry-39bfe29c01cca2"></a>

### `CONTROL_STATE_PREFER_SLIDER`

Значение `1` · Перечисление `ControlState`

Ползунок будет использоваться всегда, даже если параметр `editing_integer` включен.

<a id="entry-dc1666dde08487"></a>

### `CONTROL_STATE_HIDE`

Значение `2` · Перечисление `ControlState`

Ни стрелки вверх/вниз, ни ползунок отображаться не будут.

## Дополнительные методы в дампе Windows

<a id="entry-9da11bc66190e4"></a>

### `set_label(label: String) → void`

[editor_spin_slider.cpp, строка 587](../source/editor/894f274183448e.html#f18)

Записывает значение свойства `label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aaf10672d44955"></a>

### `get_label() → String`

[editor_spin_slider.cpp, строка 592](../source/editor/894f274183448e.html#f19)

Возвращает значение свойства `label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-82459c37949e02"></a>

### `set_suffix(suffix: String) → void`

[editor_spin_slider.cpp, строка 596](../source/editor/894f274183448e.html#f20)

Записывает значение свойства `suffix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d510b8569fd2b1"></a>

### `get_suffix() → String`

[editor_spin_slider.cpp, строка 601](../source/editor/894f274183448e.html#f21)

Возвращает значение свойства `suffix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b93fe7f08ae82a"></a>

### `set_read_only(read_only: bool) → void`

[editor_spin_slider.cpp, строка 692](../source/editor/894f274183448e.html#f28)

Записывает значение свойства `read_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3be780a75a3929"></a>

### `is_read_only() → bool`

[editor_spin_slider.cpp, строка 701](../source/editor/894f274183448e.html#f29)

Возвращает значение свойства `read_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da5b4e555ae8cc"></a>

### `set_flat(flat: bool) → void`

[editor_spin_slider.cpp, строка 705](../source/editor/894f274183448e.html#f30)

Записывает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b85ad620d2f049"></a>

### `is_flat() → bool`

[editor_spin_slider.cpp, строка 710](../source/editor/894f274183448e.html#f31)

Возвращает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c54081ed0afc8e"></a>

### `set_control_state(state: enum::EditorSpinSlider.ControlState) → void`

[editor_spin_slider.cpp, строка 552](../source/editor/894f274183448e.html#f12)

Записывает значение свойства `control_state`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8cb73897a47b33"></a>

### `get_control_state() → enum::EditorSpinSlider.ControlState`

[editor_spin_slider.cpp, строка 557](../source/editor/894f274183448e.html#f13)

Возвращает значение свойства `control_state`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c69b9bd09d00d"></a>

### `set_hide_slider(hide_slider: bool) → void`

[editor_spin_slider.cpp, строка 562](../source/editor/894f274183448e.html#f14)

Записывает значение свойства `hide_slider`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1d51c3e419f1d"></a>

### `is_hiding_slider() → bool`

[editor_spin_slider.cpp, строка 566](../source/editor/894f274183448e.html#f15)

Возвращает значение свойства `hide_slider`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-39617840f6f1b4"></a>

### `set_editing_integer(editing_integer: bool) → void`

[editor_spin_slider.cpp, строка 571](../source/editor/894f274183448e.html#f16)

Записывает значение свойства `editing_integer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff40724fc29237"></a>

### `is_editing_integer() → bool`

[editor_spin_slider.cpp, строка 583](../source/editor/894f274183448e.html#f17)

Возвращает значение свойства `editing_integer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-59438740868049"></a>

### `set_deferred_drag_mode_enabled(enabled: bool = true) → void`

[editor_spin_slider.cpp, строка 718](../source/editor/894f274183448e.html#f33)

Записывает значение свойства `deferred_drag_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce240a25d9c264"></a>

### `is_deferred_drag_mode_enabled() → bool`

[editor_spin_slider.cpp, строка 722](../source/editor/894f274183448e.html#f34)

Возвращает значение свойства `deferred_drag_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/gui/editor_spin_slider.cpp](../source/editor/894f274183448e.html)
- [editor/gui/editor_spin_slider.h](../source/editor/f157f64f506ac4.html)
