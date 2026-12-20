# InputEventMouseButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventMouse](type-InputEventMouse.md) → [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventMouseButton.xml)

Представляет собой нажатие или отпускание кнопки мыши.

Сохраняет информацию о событиях щелчка мыши. См. `Node._input`.
**Примечание:** На устройствах Wear OS вращательный ввод сопоставляется с `MOUSE_BUTTON_WHEEL_UP` и `MOUSE_BUTTON_WHEEL_DOWN`. Это можно изменить на `MOUSE_BUTTON_WHEEL_LEFT` и `MOUSE_BUTTON_WHEEL_RIGHT` с помощью настройки `ProjectSettings.input_devices/pointing/android/rotary_input_scroll_axis`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)
- [Mouse and input coordinates](../manual/tutorials/inputs/mouse_and_input_coordinates.html)

## Свойства

<a id="entry-2c6b0dcecced64"></a>

### `button_index`

Тип `int` · Запись `set_button_index` · Чтение `get_button_index` · Перечисление `MouseButton` · По умолчанию `0`

Идентификатор кнопки мыши, одна из констант кнопки `MouseButton` или колеса прокрутки.

<a id="entry-a5a6faf0f8029d"></a>

### `canceled`

Тип `bool` · Запись `set_canceled` · Чтение `is_canceled` · По умолчанию `false`

Если `true`, событие кнопки мыши отменено.

<a id="entry-cba488c8a455c8"></a>

### `double_click`

Тип `bool` · Запись `set_double_click` · Чтение `is_double_click` · По умолчанию `false`

Если `true`, состояние кнопки мыши — двойной щелчок.

<a id="entry-9f2f8f6a6a5a8e"></a>

### `factor`

Тип `float` · Запись `set_factor` · Чтение `get_factor` · По умолчанию `1.0`

Количество (или дельта) события. При использовании для высокоточных событий прокрутки это указывает количество прокрутки (вертикальной или горизонтальной). Это поддерживается только на некоторых платформах; сообщаемая чувствительность варьируется в зависимости от платформы. Может быть `0`, если не поддерживается.

<a id="entry-f689db92680c6c"></a>

### `pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, состояние кнопки мыши нажато. Если `false`, состояние кнопки мыши отпущено.

## Дополнительные методы в дампе Windows

<a id="entry-f0eb5a6ad8ee07"></a>

### `set_factor(factor: float) → void`

[input_event.cpp, строка 721](../source/core/bd2f150d9c6b41.html#f71)

Записывает значение свойства `factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f101bce278d9a"></a>

### `get_factor() → float`

[input_event.cpp, строка 725](../source/core/bd2f150d9c6b41.html#f72)

Возвращает значение свойства `factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1f70c552851ac2"></a>

### `set_button_index(button_index: enum::MouseButton) → void`

[input_event.cpp, строка 729](../source/core/bd2f150d9c6b41.html#f73)

Записывает значение свойства `button_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85689690ec1aa9"></a>

### `get_button_index() → enum::MouseButton`

[input_event.cpp, строка 734](../source/core/bd2f150d9c6b41.html#f74)

Возвращает значение свойства `button_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[input_event.cpp, строка 738](../source/core/bd2f150d9c6b41.html#f75)

Записывает значение свойства `pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1304d6eaccdd82"></a>

### `set_canceled(canceled: bool) → void`

[input_event.cpp, строка 742](../source/core/bd2f150d9c6b41.html#f76)

Записывает значение свойства `canceled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ae3a856291156"></a>

### `set_double_click(double_click: bool) → void`

[input_event.cpp, строка 746](../source/core/bd2f150d9c6b41.html#f77)

Записывает значение свойства `double_click`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c805cf83c53ae2"></a>

### `is_double_click() → bool`

[input_event.cpp, строка 750](../source/core/bd2f150d9c6b41.html#f78)

Возвращает значение свойства `double_click`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
