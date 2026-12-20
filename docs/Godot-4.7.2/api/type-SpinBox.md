# SpinBox

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpinBox.xml)

Поле ввода чисел.

[SpinBox](type-SpinBox.md) — это числовое текстовое поле ввода. Оно позволяет вводить целые числа и числа с плавающей точкой. [SpinBox](type-SpinBox.md) также имеет кнопки вверх и вниз, которые можно нажимать для увеличения или уменьшения значения. Значение также можно изменить, перетаскивая мышь вверх или вниз по стрелкам [SpinBox](type-SpinBox.md).
Кроме того, можно вводить математические выражения. Они вычисляются, когда пользователь нажимает `Enter` во время редактирования текстового поля [SpinBox](type-SpinBox.md). При этом используется класс [Expression](type-Expression.md) для анализа и оценки выражения. Затем результат выражения устанавливается как значение [SpinBox](type-SpinBox.md). Вот некоторые примеры допустимых выражений: `5 + 2 * 3`, `pow(2, 4)` и `PI + sin(0.5)`. Выражения чувствительны к регистру.
**Пример:** Создайте [SpinBox](type-SpinBox.md), отключите его контекстное меню и установите выравнивание текста по правому краю.



```gdscript
var spin_box = SpinBox.new()
add_child(spin_box)
var line_edit = spin_box.get_line_edit()
line_edit.context_menu_enabled = false
spin_box.horizontal_alignment = LineEdit.HORIZONTAL_ALIGNMENT_RIGHT
```




```csharp
var spinBox = new SpinBox();
AddChild(spinBox);
var lineEdit = spinBox.GetLineEdit();
lineEdit.ContextMenuEnabled = false;
spinBox.AlignHorizontal = LineEdit.HorizontalAlignEnum.Right;
```



См. класс [Range](type-Range.md) для получения дополнительных параметров по сравнению с [SpinBox](type-SpinBox.md).
**Примечание:** При отключенном контекстном меню [SpinBox](type-SpinBox.md) вы можете щелкнуть правой кнопкой мыши по нижней половине счетчика, чтобы установить минимальное значение, а щелчок правой кнопкой мыши по верхней половине устанавливает максимальное значение.
**Примечание:** [SpinBox](type-SpinBox.md) опирается на базовый узел [LineEdit](type-LineEdit.md). Чтобы задать тему фона [SpinBox](type-SpinBox.md), добавьте элементы темы для [LineEdit](type-LineEdit.md) и настройте их. [LineEdit](type-LineEdit.md) имеет вариацию темы `SpinBoxInnerLineEdit`, так что вы можете придать ему отличный внешний вид от обычных [LineEdit](type-LineEdit.md).
**Примечание:** Если вы хотите реализовать перетаскивание для базового [LineEdit](type-LineEdit.md), вы можете использовать `Control.set_drag_forwarding` на узле, возвращаемом `get_line_edit`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-650b1464f6b02a"></a>

### `apply() → void`

[spin_box.cpp, строка 622](../source/scene/4aaf76440d6ae1.html#f31)

Применяет текущее значение этого [SpinBox](type-SpinBox.md). Это эквивалентно нажатию `Enter` во время редактирования [LineEdit](type-LineEdit.md), используемого [SpinBox](type-SpinBox.md). Это приведет к испусканию `LineEdit.text_submitted` и оценке его текущего содержащегося выражения.

<a id="entry-80ca1f6272464e"></a>

### `get_line_edit() → LineEdit`

[spin_box.cpp, строка 194](../source/scene/4aaf76440d6ae1.html#f8)

Возвращает экземпляр [LineEdit](type-LineEdit.md) из этого [SpinBox](type-SpinBox.md). Вы можете использовать его для доступа к свойствам и методам [LineEdit](type-LineEdit.md).
**Предупреждение:** Это обязательный внутренний узел, удаление и освобождение которого может привести к сбою. Если вы хотите скрыть его или любого из его дочерних элементов, используйте свойство `CanvasItem.visible`.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Изменяет выравнивание базового [LineEdit](type-LineEdit.md).

<a id="entry-98a9b04ae69547"></a>

### `custom_arrow_round`

Тип `bool` · Запись `set_custom_arrow_round` · Чтение `is_custom_arrow_rounding` · По умолчанию `false`

Если `true`, значение будет округляться до кратного `custom_arrow_step` при взаимодействии со стрелками. В противном случае значение увеличивается на `custom_arrow_step`, а затем округляется в соответствии с `Range.step`.

<a id="entry-1e7e6abb9a0a51"></a>

### `custom_arrow_step`

Тип `float` · Запись `set_custom_arrow_step` · Чтение `get_custom_arrow_step` · По умолчанию `0.0`

Если не `0`, задает шаг при взаимодействии с кнопками со стрелками [SpinBox](type-SpinBox.md).
**Примечание:** `Range.value` по-прежнему будет округляться до значения, кратного `Range.step`.

<a id="entry-76511f7980edcb"></a>

### `editable`

Тип `bool` · Запись `set_editable` · Чтение `is_editable` · По умолчанию `true` · keywords `readonly, disabled, enabled`

Если `true`, [SpinBox](type-SpinBox.md) будет доступен для редактирования. В противном случае он будет только для чтения.

<a id="entry-16e2d30fe01209"></a>

### `prefix`

Тип `String` · Запись `set_prefix` · Чтение `get_prefix` · По умолчанию `""`

Добавляет указанную строку префикса перед числовым значением [SpinBox](type-SpinBox.md).

<a id="entry-9378bfb75402f0"></a>

### `select_all_on_focus`

Тип `bool` · Запись `set_select_all_on_focus` · Чтение `is_select_all_on_focus` · По умолчанию `false`

Если `true`, [SpinBox](type-SpinBox.md) будет выбирать весь текст, когда [LineEdit](type-LineEdit.md) получает фокус. Нажатие на кнопки вверх и вниз не вызовет это поведение.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для SpinBox.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · Переопределяет `Range` · По умолчанию `1.0`

Свойство унаследовано от [Range](type-Range.md). Здесь приведено значение для SpinBox.

Если значение параметра `value` больше `0.0`, оно всегда будет округляться до кратного значения этого свойства, превышающего `min_value`. Например, если `min_value` равно `0.1`, а step равно `0.2`, то значение параметра `value` будет ограничено значениями `0.1`, `0.3`, `0.5` и так далее. Если `rounded` также равно `true`, значение параметра `value` сначала будет округляться до кратного значения этого свойства, а затем до ближайшего целого числа.

<a id="entry-9ff76a380368df"></a>

### `suffix`

Тип `String` · Запись `set_suffix` · Чтение `get_suffix` · По умолчанию `""`

Добавляет указанную строку суффикса после числового значения [SpinBox](type-SpinBox.md).

<a id="entry-1a0d85d925c293"></a>

### `update_on_text_changed`

Тип `bool` · Запись `set_update_on_text_changed` · Чтение `get_update_on_text_changed` · По умолчанию `false`

Устанавливает значение [Range](type-Range.md) для этого [SpinBox](type-SpinBox.md), когда текст [LineEdit](type-LineEdit.md) *изменен* а не *отправлен*. См. `LineEdit.text_changed` и `LineEdit.text_submitted`.
**Примечание:** Если установлено значение `true`, это помешает вводу математических выражений в [SpinBox](type-SpinBox.md). [SpinBox](type-SpinBox.md) попытается вычислить выражение по мере ввода, что означает, что символы, такие как завершающий `+`, немедленно удаляются вычисляемым выражением.

## Элементы темы

<a id="entry-5872ab695b6273"></a>

### `down_disabled_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Цвет модуляции значка кнопки «вниз», когда кнопка отключена.

<a id="entry-fe6dc50faadb2b"></a>

### `down_hover_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет модуляции значка кнопки «вниз» при наведении на кнопку.

<a id="entry-45a97efc647cfe"></a>

### `down_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет модуляции значка кнопки «вниз».

<a id="entry-0af373bc7bd332"></a>

### `down_pressed_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет модуляции значка кнопки «вниз» при нажатии кнопки.

<a id="entry-e2a27c6460c29c"></a>

### `up_disabled_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Цвет модуляции значка кнопки «Вверх», когда кнопка отключена.

<a id="entry-614f2d066711a3"></a>

### `up_hover_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет модуляции значка кнопки «Вверх» при наведении на кнопку.

<a id="entry-71747dc0a55a28"></a>

### `up_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет модуляции значка кнопки «Вверх».

<a id="entry-0e92b10e4090ef"></a>

### `up_pressed_icon_modulate`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет модуляции значка кнопки «Вверх» при нажатии кнопки.

<a id="entry-7bbea533962329"></a>

### `buttons_vertical_separation`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальное разделение между кнопками «вверх» и «вниз».

<a id="entry-030df81d183daf"></a>

### `buttons_width`

Категория темы `constant` · Тип `int` · По умолчанию `16`

Ширина кнопок вверх и вниз. Если меньше любого значка, установленного на кнопках, соответствующий значок может перекрывать соседние элементы. Если меньше `0`, ширина автоматически подстраивается под размер значка.

<a id="entry-81499d9a2ccd32"></a>

### `field_and_buttons_separation`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Ширина горизонтального разделения между полем ввода текста ([LineEdit](type-LineEdit.md)) и кнопками.

<a id="entry-d932f33aca0349"></a>

### `set_min_buttons_width_from_icons`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Если не `0`, минимальная ширина кнопки соответствует самой широкой из всех иконок, установленных на этих кнопках, даже если `buttons_width` меньше.

**deprecated** Это свойство существует только для совместимости со старыми темами. Установка `buttons_width` на отрицательное значение имеет тот же эффект.

<a id="entry-70a31bf50b4bb4"></a>

### `down`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вниз», отображаемый в середине кнопки «Вниз» (уменьшение значения).

<a id="entry-a0282ac05a1e36"></a>

### `down_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вниз», когда кнопка отключена.

<a id="entry-7f1708b0d2cee9"></a>

### `down_hover`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вниз» при наведении на кнопку.

<a id="entry-eefed332016455"></a>

### `down_pressed`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вниз» при нажатии кнопки.

<a id="entry-463ab563079962"></a>

### `up`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вверх», отображаемый в середине кнопки «Вверх» (увеличение значения).

<a id="entry-3dfaca38a14f06"></a>

### `up_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вверх», когда кнопка отключена.

<a id="entry-ae2ab81f14c551"></a>

### `up_hover`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вверх» при наведении на кнопку.

<a id="entry-00eb366e4a9247"></a>

### `up_pressed`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки «Вверх» при нажатии кнопки.

<a id="entry-2e869d10fd120a"></a>

### `updown`

Категория темы `icon` · Тип `Texture2D`

Единая текстура, представляющая значки кнопок «вверх» и «вниз». Она отображается посередине кнопок и не меняется при взаимодействии с ними. Если назначен допустимый значок, он заменит `up` и `down`.

**deprecated** Вместо этого используйте `up` и `down`.

<a id="entry-ce386e159e58b9"></a>

### `down_background`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вниз».

<a id="entry-4744a7426e7ac7"></a>

### `down_background_disabled`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вниз» при отключении.

<a id="entry-4b72e4391f8ffb"></a>

### `down_background_hovered`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вниз» при наведении курсора.

<a id="entry-748843930e6ff2"></a>

### `down_background_pressed`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вниз» при нажатии.

<a id="entry-aa620b32f22b41"></a>

### `field_and_buttons_separator`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) рисуется в пространстве, занимаемом разделителем между полем ввода и кнопками.

<a id="entry-e5c671c736b1ff"></a>

### `up_background`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вверх».

<a id="entry-2e25be4ffc092d"></a>

### `up_background_disabled`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вверх» при отключении.

<a id="entry-1a101a885b5bfb"></a>

### `up_background_hovered`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вверх» при наведении курсора.

<a id="entry-5c8c5c2413713a"></a>

### `up_background_pressed`

Категория темы `style` · Тип `StyleBox`

Стиль фона кнопки «вверх» при нажатии.

<a id="entry-4b8a076527692d"></a>

### `up_down_buttons_separator`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) рисуется в пространстве, занимаемом разделением между кнопками «вверх» и «вниз».

## Дополнительные методы в дампе Windows

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[spin_box.cpp, строка 553](../source/scene/4aaf76440d6ae1.html#f19)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[spin_box.cpp, строка 557](../source/scene/4aaf76440d6ae1.html#f20)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-82459c37949e02"></a>

### `set_suffix(suffix: String) → void`

[spin_box.cpp, строка 561](../source/scene/4aaf76440d6ae1.html#f21)

Записывает значение свойства `suffix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d510b8569fd2b1"></a>

### `get_suffix() → String`

[spin_box.cpp, строка 570](../source/scene/4aaf76440d6ae1.html#f22)

Возвращает значение свойства `suffix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3247e11cb91a7a"></a>

### `set_prefix(prefix: String) → void`

[spin_box.cpp, строка 574](../source/scene/4aaf76440d6ae1.html#f23)

Записывает значение свойства `prefix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e5f3bd2e04b27"></a>

### `get_prefix() → String`

[spin_box.cpp, строка 583](../source/scene/4aaf76440d6ae1.html#f24)

Возвращает значение свойства `prefix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc2a41effaaeaa"></a>

### `set_editable(enabled: bool) → void`

[spin_box.cpp, строка 613](../source/scene/4aaf76440d6ae1.html#f29)

Записывает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5c5a603981679"></a>

### `set_custom_arrow_step(arrow_step: float) → void`

[spin_box.cpp, строка 626](../source/scene/4aaf76440d6ae1.html#f32)

Записывает значение свойства `custom_arrow_step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aa543478e7cc86"></a>

### `get_custom_arrow_step() → float`

[spin_box.cpp, строка 630](../source/scene/4aaf76440d6ae1.html#f33)

Возвращает значение свойства `custom_arrow_step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66e28a85fb9057"></a>

### `set_custom_arrow_round(round: bool) → void`

[spin_box.cpp, строка 634](../source/scene/4aaf76440d6ae1.html#f34)

Записывает значение свойства `custom_arrow_round`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bbb76ddfb8704"></a>

### `is_custom_arrow_rounding() → bool`

[spin_box.cpp, строка 638](../source/scene/4aaf76440d6ae1.html#f35)

Возвращает значение свойства `custom_arrow_round`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70a0e85d728611"></a>

### `is_editable() → bool`

[spin_box.cpp, строка 618](../source/scene/4aaf76440d6ae1.html#f30)

Возвращает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-01500636c6fc03"></a>

### `set_update_on_text_changed(enabled: bool) → void`

[spin_box.cpp, строка 587](../source/scene/4aaf76440d6ae1.html#f25)

Записывает значение свойства `update_on_text_changed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c10d6c77b14ce"></a>

### `get_update_on_text_changed() → bool`

[spin_box.cpp, строка 601](../source/scene/4aaf76440d6ae1.html#f26)

Возвращает значение свойства `update_on_text_changed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7361bb3267f925"></a>

### `set_select_all_on_focus(enabled: bool) → void`

[spin_box.cpp, строка 605](../source/scene/4aaf76440d6ae1.html#f27)

Записывает значение свойства `select_all_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d9b927c8f7a9c"></a>

### `is_select_all_on_focus() → bool`

[spin_box.cpp, строка 609](../source/scene/4aaf76440d6ae1.html#f28)

Возвращает значение свойства `select_all_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/spin_box.cpp](../source/scene/4aaf76440d6ae1.html)
