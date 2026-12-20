# BaseButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BaseButton.xml)

Абстрактный базовый класс для кнопок графического интерфейса.

[BaseButton](type-BaseButton.md) — абстрактный базовый класс для кнопок GUI. Сам по себе он ничего не отображает.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-de31fb760cce28"></a>

### `_pressed() → void`

[base_button.cpp, строка 224](../source/scene/019e9a782fb47f.html#f4)

Модификаторы `virtual`

Вызывается при нажатии кнопки. Если вам нужно узнать нажатое состояние кнопки (и `toggle_mode` активен), используйте вместо этого `_toggled`.

<a id="entry-c344c9a80edbcb"></a>

### `_toggled(toggled_on: bool) → void`

[base_button.cpp, строка 230](../source/scene/019e9a782fb47f.html#f5)

Модификаторы `virtual`

Вызывается при переключении кнопки (только если активен `toggle_mode`).

<a id="entry-db44edc27f5f0e"></a>

### `get_draw_mode() → int`

[base_button.cpp, строка 361](../source/scene/019e9a782fb47f.html#f16)

Модификаторы `const`

Перечисление результата `BaseButton.DrawMode`

Возвращает визуальное состояние, используемое для отрисовки кнопки. Это полезно в основном при реализации собственного кода отрисовки путем переопределения _draw() или подключения к сигналу "draw". Визуальное состояние кнопки определяется перечислением `DrawMode`.

<a id="entry-421991f3499737"></a>

### `is_hovered() → bool`

[base_button.cpp, строка 357](../source/scene/019e9a782fb47f.html#f15)

Модификаторы `const`

Возвращает `true`, если мышь вошла в кнопку и еще не покинула ее.

<a id="entry-9fca46e32161fd"></a>

### `set_pressed_no_signal(pressed: bool) → void`

[base_button.cpp, строка 337](../source/scene/019e9a782fb47f.html#f12)

Изменяет состояние `button_pressed` кнопки, не выдавая `toggled`. Используйте, когда вы просто хотите изменить состояние кнопки, не отправляя событие нажатия (например, при инициализации сцены). Работает только если `toggle_mode` равно `true`.
**Примечание:** Этот метод не отжимает другие кнопки в `button_group`.

## Свойства

<a id="entry-55a38f6a3e6567"></a>

### `action_mode`

Тип `int` · Запись `set_action_mode` · Чтение `get_action_mode` · Перечисление `BaseButton.ActionMode` · По умолчанию `1`

Определяет, когда кнопка считается нажатой.

<a id="entry-b2dded7295074f"></a>

### `button_group`

Тип `ButtonGroup` · Запись `set_button_group` · Чтение `get_button_group`

[ButtonGroup](type-ButtonGroup.md), связанная с кнопкой. Не путать с группами узлов.
**Примечание:** Кнопка будет настроена как радиокнопка, если ей назначена [ButtonGroup](type-ButtonGroup.md).

<a id="entry-412d0405333bc6"></a>

### `button_mask`

Тип `int` · Запись `set_button_mask` · Чтение `get_button_mask` · Перечисление `MouseButtonMask` · Битовая маска `true` · По умолчанию `1`

Двоичная маска для выбора кнопок мыши, на которые будет реагировать эта кнопка.
Чтобы разрешить как левый, так и правый щелчок, используйте `MOUSE_BUTTON_MASK_LEFT | MOUSE_BUTTON_MASK_RIGHT`.

<a id="entry-d0639c1fce4f58"></a>

### `button_pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, состояние кнопки нажато. Означает, что кнопка нажата или переключена (если `toggle_mode` активен). Работает только если `toggle_mode` равен `true`.
**Примечание:** Изменение значения `button_pressed` приведет к отправке `toggled`. Если вы хотите изменить состояние нажатия без отправки этого сигнала, используйте `set_pressed_no_signal`.

<a id="entry-a218a0afde8182"></a>

### `disabled`

Тип `bool` · Запись `set_disabled` · Чтение `is_disabled` · По умолчанию `false` · keywords `enabled`

Если `true`, кнопка находится в неактивном состоянии и не может быть нажата или переключена.
**Примечание:** Если кнопка неактивна при нажатии, будет подан сигнал `button_up`.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для BaseButton.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-74524ba3c35924"></a>

### `keep_pressed_outside`

Тип `bool` · Запись `set_keep_pressed_outside` · Чтение `is_keep_pressed_outside` · По умолчанию `false`

Если `true`, кнопка остается нажатой при перемещении курсора за пределы кнопки во время нажатия на нее.
**Примечание:** Это свойство влияет только на внешний вид кнопки. Сигналы будут выдаваться в тот же момент, независимо от значения этого свойства.

<a id="entry-7f645e10c782a9"></a>

### `shortcut`

Тип `Shortcut` · Запись `set_shortcut` · Чтение `get_shortcut`

[Ярлык (Shortcut)], связанный с кнопкой.

<a id="entry-f5463c071e77ee"></a>

### `shortcut_feedback`

Тип `bool` · Запись `set_shortcut_feedback` · Чтение `is_shortcut_feedback` · По умолчанию `true`

Если `true`, кнопка будет подсвечена на короткое время, когда ее ярлык активирован. Если `false` и `toggle_mode` равен `false`, ярлык активируется без какой-либо визуальной обратной связи.

<a id="entry-23b50082cdff97"></a>

### `shortcut_in_tooltip`

Тип `bool` · Запись `set_shortcut_in_tooltip` · Чтение `is_shortcut_in_tooltip_enabled` · По умолчанию `true`

Если `true`, кнопка добавит информацию о своем ярлыке во всплывающую подсказку. Это включает события ярлыка и его `Resource.resource_name`. Если и события, и имя пусты, ярлык не будет включен.
**Примечание:** Это свойство ничего не делает, если элемент управления всплывающей подсказкой настроен с помощью `Control._make_custom_tooltip`.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · По умолчанию `false`

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Сигналы

<a id="entry-ac914288f4b5b9"></a>

### `button_down()`

Издается при нажатии кнопки.

<a id="entry-82f9a5ac1433c2"></a>

### `button_up()`

Издается, когда кнопка перестает удерживаться.

<a id="entry-2a9985c589476c"></a>

### `pressed()`

[base_button.cpp, строка 288](../source/scene/019e9a782fb47f.html#f7)

Выдается, когда кнопка переключается или нажимается. Это происходит при `button_down`, если `action_mode` равно `ACTION_MODE_BUTTON_PRESS`, и при `button_up` в противном случае.
Если вам нужно узнать нажатое состояние кнопки (и `toggle_mode` активен), используйте вместо этого `toggled`.

<a id="entry-042c3a69ec03c1"></a>

### `toggled(toggled_on: bool)`

[base_button.cpp, строка 291](../source/scene/019e9a782fb47f.html#f8)

Выдается, когда кнопка была просто переключена между нажатым и нормальным состояниями (только если `toggle_mode` активен). Новое состояние содержится в аргументе `toggled_on`.

## Константы и перечисления

<a id="entry-e33f021ebba582"></a>

### `DRAW_NORMAL`

Значение `0` · Перечисление `DrawMode`

Нормальное состояние кнопок (т. е. не нажато, не наведено, не переключено и не включено).

<a id="entry-243672711e14c5"></a>

### `DRAW_PRESSED`

Значение `1` · Перечисление `DrawMode`

Состояние кнопок нажато.

<a id="entry-1b5247f7b60bf5"></a>

### `DRAW_HOVER`

Значение `2` · Перечисление `DrawMode`

Состояние кнопок наведено.

<a id="entry-b814b13c65aca7"></a>

### `DRAW_DISABLED`

Значение `3` · Перечисление `DrawMode`

Состояние кнопок — отключено.

<a id="entry-f0015db5064a6a"></a>

### `DRAW_HOVER_PRESSED`

Значение `4` · Перечисление `DrawMode`

Состояние кнопок — наведенное и нажатое.

<a id="entry-3a1fd4b981e641"></a>

### `ACTION_MODE_BUTTON_PRESS`

Значение `0` · Перечисление `ActionMode`

Для того, чтобы кнопка считалась нажатой, достаточно одного нажатия.

<a id="entry-d36f1dff5bf48b"></a>

### `ACTION_MODE_BUTTON_RELEASE`

Значение `1` · Перечисление `ActionMode`

Требуйте нажатия и последующего отпускания кнопки, прежде чем считать нажатие на нее выполненным.

## Дополнительные методы в дампе Windows

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[base_button.cpp, строка 320](../source/scene/019e9a782fb47f.html#f11)

Записывает значение свойства `button_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94622e8da39df6"></a>

### `is_pressed() → bool`

[base_button.cpp, строка 353](../source/scene/019e9a782fb47f.html#f14)

Возвращает значение свойства `button_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ebc5e3479d5a8"></a>

### `set_toggle_mode(enabled: bool) → void`

[base_button.cpp, строка 396](../source/scene/019e9a782fb47f.html#f17)

Записывает значение свойства `toggle_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-375acfd30f07dc"></a>

### `is_toggle_mode() → bool`

[base_button.cpp, строка 407](../source/scene/019e9a782fb47f.html#f18)

Возвращает значение свойства `toggle_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb66fa549da963"></a>

### `set_shortcut_in_tooltip(enabled: bool) → void`

[base_button.cpp, строка 411](../source/scene/019e9a782fb47f.html#f19)

Записывает значение свойства `shortcut_in_tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e23469ae25d84a"></a>

### `is_shortcut_in_tooltip_enabled() → bool`

[base_button.cpp, строка 418](../source/scene/019e9a782fb47f.html#f20)

Возвращает значение свойства `shortcut_in_tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-492fc9850a60ff"></a>

### `set_disabled(disabled: bool) → void`

[base_button.cpp, строка 294](../source/scene/019e9a782fb47f.html#f9)

Записывает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dc6c846019ff8"></a>

### `is_disabled() → bool`

[base_button.cpp, строка 316](../source/scene/019e9a782fb47f.html#f10)

Возвращает значение свойства `disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4cc21e94169cc3"></a>

### `set_action_mode(mode: enum::BaseButton.ActionMode) → void`

[base_button.cpp, строка 422](../source/scene/019e9a782fb47f.html#f21)

Записывает значение свойства `action_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1818ad8790bfb4"></a>

### `get_action_mode() → enum::BaseButton.ActionMode`

[base_button.cpp, строка 426](../source/scene/019e9a782fb47f.html#f22)

Возвращает значение свойства `action_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9162ab26b70f6"></a>

### `set_button_mask(mask: bitfield::MouseButtonMask) → void`

[base_button.cpp, строка 430](../source/scene/019e9a782fb47f.html#f23)

Записывает значение свойства `button_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b25bb62344077e"></a>

### `get_button_mask() → bitfield::MouseButtonMask`

[base_button.cpp, строка 434](../source/scene/019e9a782fb47f.html#f24)

Возвращает значение свойства `button_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d3bb3c40a57e97"></a>

### `set_keep_pressed_outside(enabled: bool) → void`

[base_button.cpp, строка 438](../source/scene/019e9a782fb47f.html#f25)

Записывает значение свойства `keep_pressed_outside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62c6b1c90c40a0"></a>

### `is_keep_pressed_outside() → bool`

[base_button.cpp, строка 442](../source/scene/019e9a782fb47f.html#f26)

Возвращает значение свойства `keep_pressed_outside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c615b8518be7e"></a>

### `set_shortcut_feedback(enabled: bool) → void`

[base_button.cpp, строка 446](../source/scene/019e9a782fb47f.html#f27)

Записывает значение свойства `shortcut_feedback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12b5ef056297e6"></a>

### `is_shortcut_feedback() → bool`

[base_button.cpp, строка 450](../source/scene/019e9a782fb47f.html#f28)

Возвращает значение свойства `shortcut_feedback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f859ad4ce02e7"></a>

### `set_shortcut(shortcut: Shortcut) → void`

[base_button.cpp, строка 454](../source/scene/019e9a782fb47f.html#f29)

Записывает значение свойства `shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1eae191d291962"></a>

### `get_shortcut() → Shortcut`

[base_button.cpp, строка 462](../source/scene/019e9a782fb47f.html#f30)

Возвращает значение свойства `shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d8ba629036240d"></a>

### `set_button_group(button_group: ButtonGroup) → void`

[base_button.cpp, строка 545](../source/scene/019e9a782fb47f.html#f34)

Записывает значение свойства `button_group`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d212e61f6a2b29"></a>

### `get_button_group() → ButtonGroup`

[base_button.cpp, строка 561](../source/scene/019e9a782fb47f.html#f35)

Возвращает значение свойства `button_group`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/base_button.cpp](../source/scene/019e9a782fb47f.html)
